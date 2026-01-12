/**
 * SQL 编辑器组件
 *
 * 基于 Monaco Editor 的专业 SQL 编辑器，支持语法高亮、自动补全和查询执行。
 */

import React, { useCallback, useEffect, useRef, useState } from 'react';
import Editor, { Monaco, OnMount } from '@monaco-editor/react';
import {
  Box,
  Button,
  Container,
  Grid,
  Header,
  SpaceBetween,
  Spinner,
  Tabs,
  Table,
  StatusIndicator,
  Select,
  Input,
  Icon,
  Popover,
  Badge,
} from '@cloudscape-design/components';
import { editor, languages, Position } from 'monaco-editor';
import type { QueryResult, ColumnMetadata, DataSource, SchemaMetadata, TableMetadata } from '../../types';

// ============================================================================
// 类型定义
// ============================================================================

interface SQLEditorProps {
  /** 数据源列表 */
  dataSources: DataSource[];
  /** 选中的数据源 ID */
  selectedDataSourceId?: string;
  /** 数据源变更回调 */
  onDataSourceChange?: (dataSourceId: string) => void;
  /** 初始 SQL */
  initialSql?: string;
  /** 只读模式 */
  readOnly?: boolean;
  /** 执行查询回调 */
  onExecute?: (sql: string, dataSourceId: string) => Promise<QueryResult>;
  /** 保存查询回调 */
  onSave?: (sql: string, name: string) => Promise<void>;
  /** 高度 */
  height?: string;
}

interface QueryHistory {
  id: string;
  sql: string;
  dataSourceId: string;
  executedAt: Date;
  duration: number;
  rowCount: number;
  status: 'success' | 'error';
  error?: string;
}

interface SavedQuery {
  id: string;
  name: string;
  sql: string;
  dataSourceId: string;
  createdAt: Date;
  updatedAt: Date;
}

// ============================================================================
// SQL 编辑器组件
// ============================================================================

export const SQLEditor: React.FC<SQLEditorProps> = ({
  dataSources,
  selectedDataSourceId,
  onDataSourceChange,
  initialSql = '',
  readOnly = false,
  onExecute,
  onSave,
  height = '100%',
}) => {
  // 编辑器引用
  const editorRef = useRef<editor.IStandaloneCodeEditor | null>(null);
  const monacoRef = useRef<Monaco | null>(null);

  // 状态
  const [sql, setSql] = useState(initialSql);
  const [currentDataSource, setCurrentDataSource] = useState(selectedDataSourceId);
  const [isExecuting, setIsExecuting] = useState(false);
  const [queryResult, setQueryResult] = useState<QueryResult | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [executionTime, setExecutionTime] = useState<number | null>(null);
  const [activeTab, setActiveTab] = useState('result');
  const [queryHistory, setQueryHistory] = useState<QueryHistory[]>([]);
  const [savedQueries, setSavedQueries] = useState<SavedQuery[]>([]);

  // Schema 信息（用于自动补全）
  const [schemas, setSchemas] = useState<SchemaMetadata[]>([]);
  const [tables, setTables] = useState<Map<string, TableMetadata[]>>(new Map());
  const [columns, setColumns] = useState<Map<string, ColumnMetadata[]>>(new Map());

  // ============================================================================
  // 编辑器初始化
  // ============================================================================

  const handleEditorMount: OnMount = useCallback((editor, monaco) => {
    editorRef.current = editor;
    monacoRef.current = monaco;

    // 配置 SQL 语言
    configureSqlLanguage(monaco);

    // 注册自动补全提供者
    registerCompletionProvider(monaco);

    // 添加快捷键
    editor.addAction({
      id: 'execute-query',
      label: '执行查询',
      keybindings: [monaco.KeyMod.CtrlCmd | monaco.KeyCode.Enter],
      run: () => handleExecute(),
    });

    editor.addAction({
      id: 'format-sql',
      label: '格式化 SQL',
      keybindings: [monaco.KeyMod.CtrlCmd | monaco.KeyMod.Shift | monaco.KeyCode.KeyF],
      run: () => formatSql(),
    });

    // 设置编辑器选项
    editor.updateOptions({
      fontSize: 14,
      fontFamily: 'JetBrains Mono, Consolas, Monaco, monospace',
      minimap: { enabled: false },
      lineNumbers: 'on',
      renderWhitespace: 'selection',
      tabSize: 2,
      wordWrap: 'on',
      automaticLayout: true,
      scrollBeyondLastLine: false,
    });
  }, []);

  // ============================================================================
  // SQL 语言配置
  // ============================================================================

  const configureSqlLanguage = (monaco: Monaco) => {
    // SQL 关键字
    const keywords = [
      'SELECT', 'FROM', 'WHERE', 'AND', 'OR', 'NOT', 'IN', 'LIKE', 'BETWEEN',
      'IS', 'NULL', 'TRUE', 'FALSE', 'AS', 'ON', 'JOIN', 'LEFT', 'RIGHT',
      'INNER', 'OUTER', 'FULL', 'CROSS', 'NATURAL', 'USING', 'GROUP', 'BY',
      'HAVING', 'ORDER', 'ASC', 'DESC', 'LIMIT', 'OFFSET', 'UNION', 'ALL',
      'INTERSECT', 'EXCEPT', 'DISTINCT', 'TOP', 'CASE', 'WHEN', 'THEN',
      'ELSE', 'END', 'WITH', 'RECURSIVE', 'INSERT', 'INTO', 'VALUES',
      'UPDATE', 'SET', 'DELETE', 'CREATE', 'ALTER', 'DROP', 'TABLE',
      'INDEX', 'VIEW', 'DATABASE', 'SCHEMA', 'COLUMN', 'CONSTRAINT',
      'PRIMARY', 'KEY', 'FOREIGN', 'REFERENCES', 'UNIQUE', 'CHECK',
      'DEFAULT', 'CASCADE', 'RESTRICT', 'GRANT', 'REVOKE', 'TO', 'PUBLIC',
      'EXPLAIN', 'ANALYZE', 'EXECUTE', 'PREPARE', 'DEALLOCATE',
    ];

    // SQL 函数
    const functions = [
      // 聚合函数
      'COUNT', 'SUM', 'AVG', 'MIN', 'MAX', 'ARRAY_AGG', 'STRING_AGG',
      // 字符串函数
      'CONCAT', 'SUBSTRING', 'TRIM', 'LTRIM', 'RTRIM', 'UPPER', 'LOWER',
      'LENGTH', 'REPLACE', 'SPLIT_PART', 'REGEXP_REPLACE', 'REGEXP_MATCH',
      // 日期函数
      'NOW', 'CURRENT_DATE', 'CURRENT_TIME', 'CURRENT_TIMESTAMP',
      'DATE_TRUNC', 'DATE_PART', 'EXTRACT', 'DATE_ADD', 'DATE_SUB',
      'DATEDIFF', 'TO_DATE', 'TO_TIMESTAMP', 'YEAR', 'MONTH', 'DAY',
      // 数值函数
      'ABS', 'CEIL', 'FLOOR', 'ROUND', 'TRUNC', 'MOD', 'POWER', 'SQRT',
      'SIGN', 'RANDOM', 'GREATEST', 'LEAST',
      // 条件函数
      'COALESCE', 'NULLIF', 'IF', 'IIF', 'IFNULL', 'NVL', 'DECODE',
      // 窗口函数
      'ROW_NUMBER', 'RANK', 'DENSE_RANK', 'NTILE', 'LAG', 'LEAD',
      'FIRST_VALUE', 'LAST_VALUE', 'NTH_VALUE', 'OVER', 'PARTITION',
      // 类型转换
      'CAST', 'CONVERT', 'TRY_CAST', 'TYPEOF',
      // JSON 函数
      'JSON_EXTRACT', 'JSON_VALUE', 'JSON_QUERY', 'JSON_ARRAY', 'JSON_OBJECT',
    ];

    // 设置 token 提供者
    monaco.languages.setMonarchTokensProvider('sql', {
      defaultToken: '',
      tokenPostfix: '.sql',
      ignoreCase: true,
      keywords: keywords.map(k => k.toLowerCase()),
      builtinFunctions: functions.map(f => f.toLowerCase()),
      operators: ['=', '>', '<', '!', '~', '?', ':', '==', '<=', '>=', '!=', '&&', '||', '++', '--', '+', '-', '*', '/', '&', '|', '^', '%', '<<', '>>', '>>>', '+=', '-=', '*=', '/=', '&=', '|=', '^=', '%=', '<<=', '>>=', '>>>='],
      tokenizer: {
        root: [
          { include: '@comments' },
          { include: '@whitespace' },
          { include: '@numbers' },
          { include: '@strings' },
          [/[;,.]/, 'delimiter'],
          [/[()]/, '@brackets'],
          [
            /[\w@#$]+/,
            {
              cases: {
                '@keywords': 'keyword',
                '@builtinFunctions': 'predefined',
                '@default': 'identifier',
              },
            },
          ],
          [/[<>=!%&+\-*/|~^]/, 'operator'],
        ],
        whitespace: [[/\s+/, 'white']],
        comments: [
          [/--+.*/, 'comment'],
          [/\/\*/, { token: 'comment.quote', next: '@comment' }],
        ],
        comment: [
          [/[^*/]+/, 'comment'],
          [/\*\//, { token: 'comment.quote', next: '@pop' }],
          [/./, 'comment'],
        ],
        numbers: [
          [/0[xX][0-9a-fA-F]*/, 'number'],
          [/[$][+-]*\d*(\.\d*)?/, 'number'],
          [/((\d+(\.\d*)?)|(\.\d+))([eE][\-+]?\d+)?/, 'number'],
        ],
        strings: [
          [/'/, { token: 'string', next: '@string' }],
          [/"/, { token: 'string.double', next: '@stringDouble' }],
        ],
        string: [
          [/[^']+/, 'string'],
          [/''/, 'string'],
          [/'/, { token: 'string', next: '@pop' }],
        ],
        stringDouble: [
          [/[^"]+/, 'string.double'],
          [/""/, 'string.double'],
          [/"/, { token: 'string.double', next: '@pop' }],
        ],
      },
    });
  };

  // ============================================================================
  // 自动补全
  // ============================================================================

  const registerCompletionProvider = (monaco: Monaco) => {
    monaco.languages.registerCompletionItemProvider('sql', {
      provideCompletionItems: (model, position) => {
        const word = model.getWordUntilPosition(position);
        const range = {
          startLineNumber: position.lineNumber,
          endLineNumber: position.lineNumber,
          startColumn: word.startColumn,
          endColumn: word.endColumn,
        };

        const suggestions: languages.CompletionItem[] = [];

        // 添加关键字
        const keywords = ['SELECT', 'FROM', 'WHERE', 'JOIN', 'LEFT', 'RIGHT', 'INNER', 'ON', 'AND', 'OR', 'GROUP BY', 'ORDER BY', 'HAVING', 'LIMIT', 'OFFSET'];
        keywords.forEach(keyword => {
          suggestions.push({
            label: keyword,
            kind: monaco.languages.CompletionItemKind.Keyword,
            insertText: keyword,
            range,
          });
        });

        // 添加表名（从 schema 信息）
        tables.forEach((tableList, schema) => {
          tableList.forEach(table => {
            suggestions.push({
              label: `${schema}.${table.name}`,
              kind: monaco.languages.CompletionItemKind.Class,
              insertText: `"${schema}"."${table.name}"`,
              detail: table.comment || '表',
              range,
            });
          });
        });

        // 添加列名
        columns.forEach((columnList, tableKey) => {
          columnList.forEach(col => {
            suggestions.push({
              label: col.name,
              kind: monaco.languages.CompletionItemKind.Field,
              insertText: col.name,
              detail: `${col.dataType}${col.nullable ? '' : ' NOT NULL'}`,
              range,
            });
          });
        });

        // 添加函数
        const functions = ['COUNT', 'SUM', 'AVG', 'MIN', 'MAX', 'COALESCE', 'NULLIF', 'CAST', 'EXTRACT', 'DATE_TRUNC'];
        functions.forEach(func => {
          suggestions.push({
            label: func,
            kind: monaco.languages.CompletionItemKind.Function,
            insertText: `${func}($0)`,
            insertTextRules: monaco.languages.CompletionItemInsertTextRule.InsertAsSnippet,
            range,
          });
        });

        return { suggestions };
      },
    });
  };

  // ============================================================================
  // 查询执行
  // ============================================================================

  const handleExecute = async () => {
    if (!onExecute || !currentDataSource || !sql.trim()) return;

    setIsExecuting(true);
    setError(null);
    setQueryResult(null);

    const startTime = Date.now();

    try {
      // 获取选中的 SQL（如果有选中）或全部 SQL
      const editor = editorRef.current;
      const selection = editor?.getSelection();
      let sqlToExecute = sql;

      if (selection && !selection.isEmpty()) {
        sqlToExecute = editor?.getModel()?.getValueInRange(selection) || sql;
      }

      const result = await onExecute(sqlToExecute, currentDataSource);
      const duration = Date.now() - startTime;

      setQueryResult(result);
      setExecutionTime(duration);
      setActiveTab('result');

      // 添加到历史记录
      setQueryHistory(prev => [
        {
          id: crypto.randomUUID(),
          sql: sqlToExecute,
          dataSourceId: currentDataSource,
          executedAt: new Date(),
          duration,
          rowCount: result.rowCount,
          status: 'success',
        },
        ...prev.slice(0, 99), // 保留最近 100 条
      ]);
    } catch (err) {
      const duration = Date.now() - startTime;
      const errorMessage = err instanceof Error ? err.message : '查询执行失败';
      setError(errorMessage);

      // 添加错误到历史记录
      setQueryHistory(prev => [
        {
          id: crypto.randomUUID(),
          sql,
          dataSourceId: currentDataSource,
          executedAt: new Date(),
          duration,
          rowCount: 0,
          status: 'error',
          error: errorMessage,
        },
        ...prev.slice(0, 99),
      ]);
    } finally {
      setIsExecuting(false);
    }
  };

  // ============================================================================
  // SQL 格式化
  // ============================================================================

  const formatSql = () => {
    // 简单的 SQL 格式化
    const formatted = sql
      .replace(/\s+/g, ' ')
      .replace(/,\s*/g, ',\n  ')
      .replace(/\bSELECT\b/gi, 'SELECT\n  ')
      .replace(/\bFROM\b/gi, '\nFROM')
      .replace(/\bWHERE\b/gi, '\nWHERE')
      .replace(/\bAND\b/gi, '\n  AND')
      .replace(/\bOR\b/gi, '\n  OR')
      .replace(/\bJOIN\b/gi, '\nJOIN')
      .replace(/\bLEFT\s+JOIN\b/gi, '\nLEFT JOIN')
      .replace(/\bRIGHT\s+JOIN\b/gi, '\nRIGHT JOIN')
      .replace(/\bINNER\s+JOIN\b/gi, '\nINNER JOIN')
      .replace(/\bON\b/gi, '\n  ON')
      .replace(/\bGROUP\s+BY\b/gi, '\nGROUP BY')
      .replace(/\bORDER\s+BY\b/gi, '\nORDER BY')
      .replace(/\bHAVING\b/gi, '\nHAVING')
      .replace(/\bLIMIT\b/gi, '\nLIMIT')
      .replace(/\bOFFSET\b/gi, '\nOFFSET')
      .trim();

    setSql(formatted);
  };

  // ============================================================================
  // 数据源变更
  // ============================================================================

  const handleDataSourceChange = (dataSourceId: string) => {
    setCurrentDataSource(dataSourceId);
    onDataSourceChange?.(dataSourceId);
    // TODO: 加载新数据源的 schema 信息
  };

  // ============================================================================
  // 渲染
  // ============================================================================

  return (
    <div style={{ height, display: 'flex', flexDirection: 'column' }}>
      {/* 工具栏 */}
      <Box padding="s">
        <SpaceBetween direction="horizontal" size="s">
          <Select
            selectedOption={
              currentDataSource
                ? { value: currentDataSource, label: dataSources.find(d => d.id === currentDataSource)?.name || '' }
                : null
            }
            onChange={({ detail }) => handleDataSourceChange(detail.selectedOption.value!)}
            options={dataSources.map(ds => ({ value: ds.id, label: ds.name }))}
            placeholder="选择数据源"
            disabled={readOnly}
          />

          <Button
            variant="primary"
            onClick={handleExecute}
            loading={isExecuting}
            disabled={!currentDataSource || !sql.trim() || readOnly}
            iconName="caret-right-filled"
          >
            执行 (Ctrl+Enter)
          </Button>

          <Button onClick={formatSql} disabled={readOnly}>
            格式化
          </Button>

          {onSave && (
            <Button onClick={() => {/* TODO: 保存对话框 */}} disabled={readOnly}>
              保存
            </Button>
          )}
        </SpaceBetween>
      </Box>

      {/* 编辑器区域 */}
      <div style={{ flex: 1, minHeight: '200px' }}>
        <Editor
          height="100%"
          language="sql"
          value={sql}
          onChange={value => setSql(value || '')}
          onMount={handleEditorMount}
          theme="vs-dark"
          options={{
            readOnly,
          }}
        />
      </div>

      {/* 结果区域 */}
      <div style={{ flex: 1, minHeight: '200px', overflow: 'auto' }}>
        <Tabs
          activeTabId={activeTab}
          onChange={({ detail }) => setActiveTab(detail.activeTabId)}
          tabs={[
            {
              id: 'result',
              label: (
                <span>
                  结果
                  {queryResult && (
                    <Badge color="blue">{queryResult.rowCount}</Badge>
                  )}
                </span>
              ),
              content: (
                <Box padding="s">
                  {isExecuting && (
                    <Box textAlign="center" padding="l">
                      <Spinner size="large" />
                      <Box variant="p">正在执行查询...</Box>
                    </Box>
                  )}

                  {error && (
                    <Box padding="s">
                      <StatusIndicator type="error">{error}</StatusIndicator>
                    </Box>
                  )}

                  {queryResult && !error && (
                    <SpaceBetween size="s">
                      <Box variant="small" color="text-status-info">
                        返回 {queryResult.rowCount} 行，耗时 {executionTime}ms
                      </Box>
                      <Table
                        columnDefinitions={queryResult.columns.map(col => ({
                          id: col.name,
                          header: col.name,
                          cell: (item: Record<string, any>) => {
                            const value = item[col.name];
                            if (value === null || value === undefined) {
                              return <span style={{ color: '#888', fontStyle: 'italic' }}>NULL</span>;
                            }
                            if (typeof value === 'object') {
                              return JSON.stringify(value);
                            }
                            return String(value);
                          },
                        }))}
                        items={queryResult.rows.map((row, i) => {
                          const obj: Record<string, any> = { _index: i };
                          queryResult.columns.forEach((col, j) => {
                            obj[col.name] = row[j];
                          });
                          return obj;
                        })}
                        variant="embedded"
                        stripedRows
                        stickyHeader
                        wrapLines
                      />
                    </SpaceBetween>
                  )}
                </Box>
              ),
            },
            {
              id: 'history',
              label: `历史 (${queryHistory.length})`,
              content: (
                <Box padding="s">
                  <Table
                    columnDefinitions={[
                      {
                        id: 'sql',
                        header: 'SQL',
                        cell: item => (
                          <Popover
                            content={<pre style={{ maxWidth: '500px', overflow: 'auto' }}>{item.sql}</pre>}
                            position="right"
                          >
                            <span style={{ cursor: 'pointer' }}>
                              {item.sql.substring(0, 50)}...
                            </span>
                          </Popover>
                        ),
                      },
                      {
                        id: 'status',
                        header: '状态',
                        cell: item => (
                          <StatusIndicator type={item.status === 'success' ? 'success' : 'error'}>
                            {item.status === 'success' ? '成功' : '失败'}
                          </StatusIndicator>
                        ),
                      },
                      {
                        id: 'rowCount',
                        header: '行数',
                        cell: item => item.rowCount,
                      },
                      {
                        id: 'duration',
                        header: '耗时',
                        cell: item => `${item.duration}ms`,
                      },
                      {
                        id: 'time',
                        header: '执行时间',
                        cell: item => new Date(item.executedAt).toLocaleString(),
                      },
                      {
                        id: 'actions',
                        header: '操作',
                        cell: item => (
                          <Button
                            variant="inline-link"
                            onClick={() => setSql(item.sql)}
                          >
                            复用
                          </Button>
                        ),
                      },
                    ]}
                    items={queryHistory}
                    variant="embedded"
                    empty="暂无执行历史"
                  />
                </Box>
              ),
            },
            {
              id: 'saved',
              label: `已保存 (${savedQueries.length})`,
              content: (
                <Box padding="s">
                  {savedQueries.length === 0 ? (
                    <Box textAlign="center" padding="l" color="text-status-inactive">
                      暂无保存的查询
                    </Box>
                  ) : (
                    <Table
                      columnDefinitions={[
                        { id: 'name', header: '名称', cell: item => item.name },
                        {
                          id: 'sql',
                          header: 'SQL',
                          cell: item => item.sql.substring(0, 50) + '...',
                        },
                        {
                          id: 'updatedAt',
                          header: '更新时间',
                          cell: item => new Date(item.updatedAt).toLocaleDateString(),
                        },
                        {
                          id: 'actions',
                          header: '操作',
                          cell: item => (
                            <SpaceBetween direction="horizontal" size="xs">
                              <Button variant="inline-link" onClick={() => setSql(item.sql)}>
                                加载
                              </Button>
                              <Button variant="inline-link">删除</Button>
                            </SpaceBetween>
                          ),
                        },
                      ]}
                      items={savedQueries}
                      variant="embedded"
                    />
                  )}
                </Box>
              ),
            },
          ]}
        />
      </div>
    </div>
  );
};

export default SQLEditor;
