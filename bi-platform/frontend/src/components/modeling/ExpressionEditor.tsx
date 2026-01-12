/**
 * 表达式编辑器组件
 *
 * 基于 Monaco Editor 的专业表达式编辑器，支持：
 * - 语法高亮（字段名、函数、运算符、字符串、数字）
 * - 函数自动补全
 * - 字段名自动补全
 * - 悬停文档提示
 * - 错误标记
 */

import React, { useCallback, useEffect, useRef, useMemo } from 'react';
import Editor, { Monaco, OnMount } from '@monaco-editor/react';
import { editor, languages, Position, IRange } from 'monaco-editor';
import { Box, Spinner, StatusIndicator } from '@cloudscape-design/components';
import type { FieldConfig } from '../../types';
import {
  EXPRESSION_FUNCTIONS,
  generateFunctionCompletionItem,
  getFunctionByName,
  getAllFunctionNames,
  getCategoryLabel,
} from './functions';

// ============================================================================
// 类型定义
// ============================================================================

export interface ExpressionEditorProps {
  /** 表达式值 */
  value: string;
  /** 值变更回调 */
  onChange: (value: string) => void;
  /** 可用字段列表 */
  fields: FieldConfig[];
  /** 验证错误 */
  errors?: ExpressionError[];
  /** 是否只读 */
  readOnly?: boolean;
  /** 高度 */
  height?: string;
  /** 占位符 */
  placeholder?: string;
  /** 是否显示行号 */
  showLineNumbers?: boolean;
  /** 插入文本的回调（用于外部触发插入） */
  onInsertText?: (insert: (text: string) => void) => void;
}

export interface ExpressionError {
  /** 错误消息 */
  message: string;
  /** 错误位置 */
  position?: {
    line: number;
    column: number;
    endLine?: number;
    endColumn?: number;
  };
  /** 错误严重程度 */
  severity?: 'error' | 'warning' | 'info';
}

// ============================================================================
// 常量
// ============================================================================

// 表达式语言 ID
const EXPRESSION_LANGUAGE_ID = 'biExpression';

// 运算符
const OPERATORS = ['+', '-', '*', '/', '%', '=', '!=', '<>', '<', '>', '<=', '>='];

// 关键字
const KEYWORDS = ['AND', 'OR', 'NOT', 'IN', 'LIKE', 'BETWEEN', 'IS', 'NULL', 'TRUE', 'FALSE', 'AS', 'OVER', 'PARTITION', 'BY', 'ORDER', 'ASC', 'DESC', 'WHEN', 'THEN', 'ELSE', 'END', 'CASE'];

// ============================================================================
// 表达式编辑器组件
// ============================================================================

export const ExpressionEditor: React.FC<ExpressionEditorProps> = ({
  value,
  onChange,
  fields,
  errors = [],
  readOnly = false,
  height = '150px',
  placeholder = '输入表达式，例如: SUM([销售额]) / COUNT([订单ID])',
  showLineNumbers = false,
  onInsertText,
}) => {
  // 编辑器引用
  const editorRef = useRef<editor.IStandaloneCodeEditor | null>(null);
  const monacoRef = useRef<Monaco | null>(null);
  const decorationsRef = useRef<string[]>([]);

  // 记忆化字段名列表
  const fieldNames = useMemo(() => fields.map((f) => f.name), [fields]);
  const fieldDisplayNames = useMemo(
    () => fields.map((f) => f.displayName || f.name),
    [fields]
  );

  // ============================================================================
  // 编辑器初始化
  // ============================================================================

  const handleEditorMount: OnMount = useCallback(
    (editorInstance, monaco) => {
      editorRef.current = editorInstance;
      monacoRef.current = monaco;

      // 注册自定义语言
      registerExpressionLanguage(monaco, fields);

      // 注册自动补全提供者
      registerCompletionProvider(monaco, fields);

      // 注册悬停提供者
      registerHoverProvider(monaco, fields);

      // 设置编辑器选项
      editorInstance.updateOptions({
        fontSize: 14,
        fontFamily: 'JetBrains Mono, Consolas, Monaco, monospace',
        minimap: { enabled: false },
        lineNumbers: showLineNumbers ? 'on' : 'off',
        renderWhitespace: 'none',
        tabSize: 2,
        wordWrap: 'on',
        automaticLayout: true,
        scrollBeyondLastLine: false,
        folding: false,
        glyphMargin: false,
        lineDecorationsWidth: 0,
        lineNumbersMinChars: showLineNumbers ? 3 : 0,
        overviewRulerLanes: 0,
        hideCursorInOverviewRuler: true,
        scrollbar: {
          vertical: 'auto',
          horizontal: 'auto',
          verticalScrollbarSize: 8,
          horizontalScrollbarSize: 8,
        },
        padding: {
          top: 8,
          bottom: 8,
        },
      });

      // 提供插入文本的方法给外部
      if (onInsertText) {
        onInsertText((text: string) => {
          const selection = editorInstance.getSelection();
          if (selection) {
            editorInstance.executeEdits('insert', [
              {
                range: selection,
                text,
                forceMoveMarkers: true,
              },
            ]);
            editorInstance.focus();
          }
        });
      }
    },
    [fields, showLineNumbers, onInsertText]
  );

  // ============================================================================
  // 错误标记
  // ============================================================================

  useEffect(() => {
    const editor = editorRef.current;
    const monaco = monacoRef.current;
    if (!editor || !monaco) return;

    const model = editor.getModel();
    if (!model) return;

    // 清除旧的标记
    monaco.editor.setModelMarkers(model, 'expression', []);

    // 添加新的错误标记
    if (errors.length > 0) {
      const markers: editor.IMarkerData[] = errors.map((err) => ({
        severity:
          err.severity === 'warning'
            ? monaco.MarkerSeverity.Warning
            : err.severity === 'info'
            ? monaco.MarkerSeverity.Info
            : monaco.MarkerSeverity.Error,
        message: err.message,
        startLineNumber: err.position?.line || 1,
        startColumn: err.position?.column || 1,
        endLineNumber: err.position?.endLine || err.position?.line || 1,
        endColumn: err.position?.endColumn || err.position?.column || model.getLineMaxColumn(err.position?.line || 1),
      }));

      monaco.editor.setModelMarkers(model, 'expression', markers);
    }
  }, [errors]);

  // ============================================================================
  // 渲染
  // ============================================================================

  return (
    <Box>
      <div
        style={{
          border: errors.length > 0 ? '1px solid #d91515' : '1px solid #d5dbdb',
          borderRadius: 4,
          overflow: 'hidden',
        }}
      >
        <Editor
          height={height}
          language={EXPRESSION_LANGUAGE_ID}
          value={value}
          onChange={(v) => onChange(v || '')}
          onMount={handleEditorMount}
          theme="vs"
          loading={
            <Box textAlign="center" padding="s">
              <Spinner />
            </Box>
          }
          options={{
            readOnly,
          }}
        />
      </div>

      {/* 占位符提示 */}
      {!value && placeholder && (
        <Box
          variant="small"
          color="text-status-inactive"
          padding={{ top: 'xxs' }}
        >
          {placeholder}
        </Box>
      )}

      {/* 错误提示 */}
      {errors.length > 0 && (
        <Box padding={{ top: 'xs' }}>
          {errors.map((err, index) => (
            <StatusIndicator
              key={index}
              type={
                err.severity === 'warning'
                  ? 'warning'
                  : err.severity === 'info'
                  ? 'info'
                  : 'error'
              }
            >
              {err.message}
            </StatusIndicator>
          ))}
        </Box>
      )}
    </Box>
  );
};

// ============================================================================
// 语言注册
// ============================================================================

function registerExpressionLanguage(monaco: Monaco, fields: FieldConfig[]) {
  // 检查语言是否已注册
  const languages = monaco.languages.getLanguages();
  if (languages.some((lang) => lang.id === EXPRESSION_LANGUAGE_ID)) {
    return;
  }

  // 注册语言
  monaco.languages.register({ id: EXPRESSION_LANGUAGE_ID });

  // 获取所有函数名
  const functionNames = getAllFunctionNames();
  const fieldNames = fields.map((f) => f.name);

  // 设置 token 提供者
  monaco.languages.setMonarchTokensProvider(EXPRESSION_LANGUAGE_ID, {
    defaultToken: '',
    tokenPostfix: '.expr',
    ignoreCase: true,

    keywords: KEYWORDS.map((k) => k.toLowerCase()),
    functions: functionNames.map((f) => f.toLowerCase()),
    operators: OPERATORS,

    // 转义字符
    escapes: /\\(?:[abfnrtv\\"']|x[0-9A-Fa-f]{1,4}|u[0-9A-Fa-f]{4}|U[0-9A-Fa-f]{8})/,

    tokenizer: {
      root: [
        // 字段名 [field_name]
        [/\[[^\]]+\]/, 'variable.field'],

        // 注释
        [/\/\/.*$/, 'comment'],
        [/\/\*/, 'comment', '@comment'],

        // 字符串
        [/"([^"\\]|\\.)*$/, 'string.invalid'], // 未闭合的字符串
        [/'([^'\\]|\\.)*$/, 'string.invalid'],
        [/"/, 'string', '@string_double'],
        [/'/, 'string', '@string_single'],

        // 数字
        [/\d*\.\d+([eE][\-+]?\d+)?/, 'number.float'],
        [/\d+/, 'number'],

        // 分隔符和括号
        [/[;,.]/, 'delimiter'],
        [/[()]/, 'bracket'],

        // 标识符
        [
          /[a-zA-Z_]\w*/,
          {
            cases: {
              '@keywords': 'keyword',
              '@functions': 'function',
              '@default': 'identifier',
            },
          },
        ],

        // 运算符
        [/[<>=!]+/, 'operator'],
        [/[+\-*/%]/, 'operator'],

        // 空白
        [/\s+/, 'white'],
      ],

      comment: [
        [/[^/*]+/, 'comment'],
        [/\*\//, 'comment', '@pop'],
        [/[/*]/, 'comment'],
      ],

      string_double: [
        [/[^\\"]+/, 'string'],
        [/@escapes/, 'string.escape'],
        [/\\./, 'string.escape.invalid'],
        [/"/, 'string', '@pop'],
      ],

      string_single: [
        [/[^\\']+/, 'string'],
        [/@escapes/, 'string.escape'],
        [/\\./, 'string.escape.invalid'],
        [/'/, 'string', '@pop'],
      ],
    },
  });

  // 设置语言配置
  monaco.languages.setLanguageConfiguration(EXPRESSION_LANGUAGE_ID, {
    comments: {
      lineComment: '//',
      blockComment: ['/*', '*/'],
    },
    brackets: [
      ['(', ')'],
      ['[', ']'],
    ],
    autoClosingPairs: [
      { open: '(', close: ')' },
      { open: '[', close: ']' },
      { open: '"', close: '"' },
      { open: "'", close: "'" },
    ],
    surroundingPairs: [
      { open: '(', close: ')' },
      { open: '[', close: ']' },
      { open: '"', close: '"' },
      { open: "'", close: "'" },
    ],
  });

  // 定义主题颜色
  monaco.editor.defineTheme('expressionTheme', {
    base: 'vs',
    inherit: true,
    rules: [
      { token: 'variable.field', foreground: '0972D3', fontStyle: 'bold' },
      { token: 'function', foreground: '9C27B0' },
      { token: 'keyword', foreground: '0066FF' },
      { token: 'string', foreground: 'A31515' },
      { token: 'number', foreground: '098658' },
      { token: 'operator', foreground: '000000' },
      { token: 'comment', foreground: '008000' },
    ],
    colors: {},
  });
}

// ============================================================================
// 自动补全
// ============================================================================

function registerCompletionProvider(monaco: Monaco, fields: FieldConfig[]) {
  monaco.languages.registerCompletionItemProvider(EXPRESSION_LANGUAGE_ID, {
    triggerCharacters: ['[', '.', '('],

    provideCompletionItems: (model, position) => {
      const word = model.getWordUntilPosition(position);
      const range: IRange = {
        startLineNumber: position.lineNumber,
        endLineNumber: position.lineNumber,
        startColumn: word.startColumn,
        endColumn: word.endColumn,
      };

      // 检查是否在输入字段名
      const textUntilPosition = model.getValueInRange({
        startLineNumber: position.lineNumber,
        startColumn: 1,
        endLineNumber: position.lineNumber,
        endColumn: position.column,
      });

      const isInsideFieldBracket = /\[[^\]]*$/.test(textUntilPosition);

      const suggestions: languages.CompletionItem[] = [];

      // 添加字段补全
      fields.forEach((field) => {
        const insertText = isInsideFieldBracket
          ? `${field.name}]`
          : `[${field.name}]`;

        suggestions.push({
          label: field.displayName || field.name,
          kind: monaco.languages.CompletionItemKind.Field,
          insertText,
          range,
          detail: `${field.fieldType === 'measure' ? '度量' : '维度'} - ${field.dataType}`,
          documentation: field.description || `字段: ${field.sourceColumn}`,
          sortText: '0' + field.name, // 字段优先排序
        });
      });

      // 如果不在字段括号内，添加函数补全
      if (!isInsideFieldBracket) {
        EXPRESSION_FUNCTIONS.forEach((func) => {
          const completion = generateFunctionCompletionItem(func);
          suggestions.push({
            label: completion.label,
            kind: monaco.languages.CompletionItemKind.Function,
            insertText: completion.insertText,
            insertTextRules: monaco.languages.CompletionItemInsertTextRule.InsertAsSnippet,
            range,
            detail: completion.detail,
            documentation: {
              value: completion.documentation,
              isTrusted: true,
            },
            sortText: '1' + func.name, // 函数排在字段后面
          });
        });

        // 添加关键字补全
        KEYWORDS.forEach((keyword) => {
          suggestions.push({
            label: keyword,
            kind: monaco.languages.CompletionItemKind.Keyword,
            insertText: keyword,
            range,
            sortText: '2' + keyword,
          });
        });
      }

      return { suggestions };
    },
  });
}

// ============================================================================
// 悬停提示
// ============================================================================

function registerHoverProvider(monaco: Monaco, fields: FieldConfig[]) {
  monaco.languages.registerHoverProvider(EXPRESSION_LANGUAGE_ID, {
    provideHover: (model, position) => {
      const word = model.getWordAtPosition(position);
      if (!word) return null;

      const wordText = word.word.toUpperCase();

      // 检查是否是函数
      const func = getFunctionByName(wordText);
      if (func) {
        const paramDocs = func.parameters
          .map(
            (p) =>
              `- **${p.name}** (${Array.isArray(p.type) ? p.type.join(' | ') : p.type}${p.required ? '' : ', 可选'}): ${p.description}`
          )
          .join('\n');

        const examples = func.examples.map((e) => `\`${e}\``).join('\n');

        return {
          range: {
            startLineNumber: position.lineNumber,
            startColumn: word.startColumn,
            endLineNumber: position.lineNumber,
            endColumn: word.endColumn,
          },
          contents: [
            {
              value: `### ${func.name}\n\n${func.description}\n\n**分类:** ${getCategoryLabel(func.category)}\n\n**语法:** \`${func.syntax}\`\n\n**参数:**\n${paramDocs || '无参数'}\n\n**示例:**\n${examples}`,
            },
          ],
        };
      }

      // 检查是否是字段（在方括号内）
      const lineContent = model.getLineContent(position.lineNumber);
      const beforeWord = lineContent.substring(0, word.startColumn - 1);
      const afterWord = lineContent.substring(word.endColumn - 1);

      if (beforeWord.endsWith('[') || (beforeWord.includes('[') && !beforeWord.includes(']'))) {
        const field = fields.find(
          (f) =>
            f.name.toLowerCase() === word.word.toLowerCase() ||
            f.displayName?.toLowerCase() === word.word.toLowerCase()
        );

        if (field) {
          return {
            range: {
              startLineNumber: position.lineNumber,
              startColumn: word.startColumn,
              endLineNumber: position.lineNumber,
              endColumn: word.endColumn,
            },
            contents: [
              {
                value: `### ${field.displayName || field.name}\n\n**类型:** ${field.fieldType === 'measure' ? '度量' : '维度'}\n\n**数据类型:** ${field.dataType}\n\n**源列:** ${field.sourceColumn}\n\n${field.description ? `**描述:** ${field.description}` : ''}`,
              },
            ],
          };
        }
      }

      return null;
    },
  });
}

export default ExpressionEditor;
