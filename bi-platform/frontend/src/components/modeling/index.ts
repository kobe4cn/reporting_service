/**
 * 数据建模组件导出
 *
 * 提供可视化数据建模工具，包括：
 * - ER 图编辑器
 * - 表节点
 * - 关系边
 * - 字段配置面板
 * - 计算字段编辑器
 * - 表达式编辑器
 * - 函数选择器
 */

export { ERDiagramEditor } from './ERDiagramEditor';
export { TableNode } from './TableNode';
export { RelationshipEdge } from './RelationshipEdge';
export { FieldConfigPanel } from './FieldConfigPanel';

// 计算字段相关组件
export { CalculatedFieldEditor } from './CalculatedFieldEditor';
export { ExpressionEditor } from './ExpressionEditor';
export { FunctionPicker } from './FunctionPicker';

// 函数定义和工具
export {
  EXPRESSION_FUNCTIONS,
  FUNCTION_CATEGORIES,
  getFunctionsByCategory,
  searchFunctions,
  getFunctionByName,
  getAggregateFunctions,
  getWindowFunctions,
  getAllFunctionNames,
  getCategoryLabel,
  generateFunctionCompletionItem,
} from './functions';

// 类型导出
export type { TableNodeData } from './TableNode';
export type { RelationshipEdgeData } from './RelationshipEdge';
export type { ExpressionEditorProps, ExpressionError } from './ExpressionEditor';
export type { FunctionPickerProps } from './FunctionPicker';
export type { CalculatedFieldEditorProps } from './CalculatedFieldEditor';
export type {
  FunctionDefinition,
  FunctionParameter,
  FunctionCategory,
  CategoryInfo,
} from './functions';
