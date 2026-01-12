/**
 * 计算字段表达式函数定义
 *
 * 定义所有支持的表达式函数，包括：
 * - 聚合函数 (SUM, AVG, COUNT 等)
 * - 日期函数 (YEAR, MONTH, DATEDIFF 等)
 * - 字符串函数 (CONCAT, UPPER, LOWER 等)
 * - 逻辑函数 (IF, CASE, COALESCE 等)
 * - 数学函数 (ROUND, ABS, FLOOR 等)
 * - 窗口函数 (ROW_NUMBER, RANK 等)
 */

import type { DataType } from '../../types';

// ============================================================================
// 类型定义
// ============================================================================

/** 函数分类 */
export type FunctionCategory =
  | 'aggregate'
  | 'scalar'
  | 'date'
  | 'string'
  | 'logical'
  | 'math'
  | 'window'
  | 'conversion';

/** 函数参数定义 */
export interface FunctionParameter {
  /** 参数名称 */
  name: string;
  /** 参数类型，可以是单一类型或多个可接受类型 */
  type: DataType | DataType[] | 'any';
  /** 是否必填 */
  required: boolean;
  /** 参数描述 */
  description: string;
  /** 默认值 */
  defaultValue?: string;
}

/** 函数定义 */
export interface FunctionDefinition {
  /** 函数名称 */
  name: string;
  /** 函数分类 */
  category: FunctionCategory;
  /** 函数描述 */
  description: string;
  /** 语法格式 */
  syntax: string;
  /** 使用示例 */
  examples: string[];
  /** 返回类型 */
  returnType: DataType | 'same_as_input';
  /** 参数列表 */
  parameters: FunctionParameter[];
  /** 是否为聚合函数（影响在表达式中的使用方式） */
  isAggregate?: boolean;
  /** 是否为窗口函数 */
  isWindow?: boolean;
}

/** 分类信息 */
export interface CategoryInfo {
  id: FunctionCategory;
  name: string;
  description: string;
  icon: string;
}

// ============================================================================
// 分类定义
// ============================================================================

export const FUNCTION_CATEGORIES: CategoryInfo[] = [
  {
    id: 'aggregate',
    name: '聚合函数',
    description: '对一组值执行计算并返回单个值',
    icon: 'group-active',
  },
  {
    id: 'math',
    name: '数学函数',
    description: '执行数学运算',
    icon: 'status-positive',
  },
  {
    id: 'string',
    name: '字符串函数',
    description: '处理文本数据',
    icon: 'file',
  },
  {
    id: 'date',
    name: '日期函数',
    description: '处理日期和时间',
    icon: 'calendar',
  },
  {
    id: 'logical',
    name: '逻辑函数',
    description: '条件判断和逻辑运算',
    icon: 'check',
  },
  {
    id: 'window',
    name: '窗口函数',
    description: '在数据窗口上执行计算',
    icon: 'view-full',
  },
  {
    id: 'conversion',
    name: '转换函数',
    description: '数据类型转换',
    icon: 'refresh',
  },
];

// ============================================================================
// 函数定义
// ============================================================================

export const EXPRESSION_FUNCTIONS: FunctionDefinition[] = [
  // ==================== 聚合函数 ====================
  {
    name: 'SUM',
    category: 'aggregate',
    description: '计算数值字段的总和',
    syntax: 'SUM([字段名])',
    examples: ['SUM([销售额])', 'SUM([数量] * [单价])'],
    returnType: 'decimal',
    parameters: [
      {
        name: 'expression',
        type: ['integer', 'float', 'decimal'],
        required: true,
        description: '要求和的数值表达式',
      },
    ],
    isAggregate: true,
  },
  {
    name: 'AVG',
    category: 'aggregate',
    description: '计算数值字段的平均值',
    syntax: 'AVG([字段名])',
    examples: ['AVG([价格])', 'AVG([评分])'],
    returnType: 'decimal',
    parameters: [
      {
        name: 'expression',
        type: ['integer', 'float', 'decimal'],
        required: true,
        description: '要计算平均值的数值表达式',
      },
    ],
    isAggregate: true,
  },
  {
    name: 'COUNT',
    category: 'aggregate',
    description: '计算记录数量',
    syntax: 'COUNT([字段名])',
    examples: ['COUNT([订单ID])', 'COUNT(*)'],
    returnType: 'integer',
    parameters: [
      {
        name: 'expression',
        type: 'any',
        required: true,
        description: '要计数的字段，使用 * 计算所有记录',
      },
    ],
    isAggregate: true,
  },
  {
    name: 'COUNTD',
    category: 'aggregate',
    description: '计算不重复值的数量',
    syntax: 'COUNTD([字段名])',
    examples: ['COUNTD([客户ID])', 'COUNTD([产品类别])'],
    returnType: 'integer',
    parameters: [
      {
        name: 'expression',
        type: 'any',
        required: true,
        description: '要去重计数的字段',
      },
    ],
    isAggregate: true,
  },
  {
    name: 'MIN',
    category: 'aggregate',
    description: '返回最小值',
    syntax: 'MIN([字段名])',
    examples: ['MIN([日期])', 'MIN([价格])'],
    returnType: 'same_as_input',
    parameters: [
      {
        name: 'expression',
        type: ['integer', 'float', 'decimal', 'date', 'datetime', 'string'],
        required: true,
        description: '要查找最小值的表达式',
      },
    ],
    isAggregate: true,
  },
  {
    name: 'MAX',
    category: 'aggregate',
    description: '返回最大值',
    syntax: 'MAX([字段名])',
    examples: ['MAX([日期])', 'MAX([销售额])'],
    returnType: 'same_as_input',
    parameters: [
      {
        name: 'expression',
        type: ['integer', 'float', 'decimal', 'date', 'datetime', 'string'],
        required: true,
        description: '要查找最大值的表达式',
      },
    ],
    isAggregate: true,
  },
  {
    name: 'MEDIAN',
    category: 'aggregate',
    description: '返回中位数',
    syntax: 'MEDIAN([字段名])',
    examples: ['MEDIAN([销售额])', 'MEDIAN([年龄])'],
    returnType: 'decimal',
    parameters: [
      {
        name: 'expression',
        type: ['integer', 'float', 'decimal'],
        required: true,
        description: '要计算中位数的数值表达式',
      },
    ],
    isAggregate: true,
  },
  {
    name: 'STDDEV',
    category: 'aggregate',
    description: '返回标准差',
    syntax: 'STDDEV([字段名])',
    examples: ['STDDEV([成绩])', 'STDDEV([销售额])'],
    returnType: 'decimal',
    parameters: [
      {
        name: 'expression',
        type: ['integer', 'float', 'decimal'],
        required: true,
        description: '要计算标准差的数值表达式',
      },
    ],
    isAggregate: true,
  },
  {
    name: 'VARIANCE',
    category: 'aggregate',
    description: '返回方差',
    syntax: 'VARIANCE([字段名])',
    examples: ['VARIANCE([数量])'],
    returnType: 'decimal',
    parameters: [
      {
        name: 'expression',
        type: ['integer', 'float', 'decimal'],
        required: true,
        description: '要计算方差的数值表达式',
      },
    ],
    isAggregate: true,
  },

  // ==================== 数学函数 ====================
  {
    name: 'ABS',
    category: 'math',
    description: '返回绝对值',
    syntax: 'ABS(number)',
    examples: ['ABS([利润])', 'ABS(-100)'],
    returnType: 'same_as_input',
    parameters: [
      {
        name: 'number',
        type: ['integer', 'float', 'decimal'],
        required: true,
        description: '要取绝对值的数值',
      },
    ],
  },
  {
    name: 'ROUND',
    category: 'math',
    description: '四舍五入到指定小数位',
    syntax: 'ROUND(number, decimals)',
    examples: ['ROUND([价格], 2)', 'ROUND([比率], 0)'],
    returnType: 'decimal',
    parameters: [
      {
        name: 'number',
        type: ['integer', 'float', 'decimal'],
        required: true,
        description: '要四舍五入的数值',
      },
      {
        name: 'decimals',
        type: 'integer',
        required: false,
        description: '小数位数，默认为 0',
        defaultValue: '0',
      },
    ],
  },
  {
    name: 'FLOOR',
    category: 'math',
    description: '向下取整',
    syntax: 'FLOOR(number)',
    examples: ['FLOOR([分数])', 'FLOOR(3.7)'],
    returnType: 'integer',
    parameters: [
      {
        name: 'number',
        type: ['integer', 'float', 'decimal'],
        required: true,
        description: '要向下取整的数值',
      },
    ],
  },
  {
    name: 'CEILING',
    category: 'math',
    description: '向上取整',
    syntax: 'CEILING(number)',
    examples: ['CEILING([价格])', 'CEILING(3.2)'],
    returnType: 'integer',
    parameters: [
      {
        name: 'number',
        type: ['integer', 'float', 'decimal'],
        required: true,
        description: '要向上取整的数值',
      },
    ],
  },
  {
    name: 'POWER',
    category: 'math',
    description: '计算幂',
    syntax: 'POWER(base, exponent)',
    examples: ['POWER(2, 3)', 'POWER([数量], 2)'],
    returnType: 'decimal',
    parameters: [
      {
        name: 'base',
        type: ['integer', 'float', 'decimal'],
        required: true,
        description: '底数',
      },
      {
        name: 'exponent',
        type: ['integer', 'float', 'decimal'],
        required: true,
        description: '指数',
      },
    ],
  },
  {
    name: 'SQRT',
    category: 'math',
    description: '计算平方根',
    syntax: 'SQRT(number)',
    examples: ['SQRT(16)', 'SQRT([面积])'],
    returnType: 'decimal',
    parameters: [
      {
        name: 'number',
        type: ['integer', 'float', 'decimal'],
        required: true,
        description: '要计算平方根的非负数值',
      },
    ],
  },
  {
    name: 'LOG',
    category: 'math',
    description: '计算自然对数',
    syntax: 'LOG(number)',
    examples: ['LOG([增长率])', 'LOG(100)'],
    returnType: 'decimal',
    parameters: [
      {
        name: 'number',
        type: ['integer', 'float', 'decimal'],
        required: true,
        description: '要计算对数的正数值',
      },
    ],
  },
  {
    name: 'MOD',
    category: 'math',
    description: '取余数',
    syntax: 'MOD(dividend, divisor)',
    examples: ['MOD(10, 3)', 'MOD([序号], 2)'],
    returnType: 'integer',
    parameters: [
      {
        name: 'dividend',
        type: ['integer', 'float', 'decimal'],
        required: true,
        description: '被除数',
      },
      {
        name: 'divisor',
        type: ['integer', 'float', 'decimal'],
        required: true,
        description: '除数',
      },
    ],
  },

  // ==================== 字符串函数 ====================
  {
    name: 'CONCAT',
    category: 'string',
    description: '连接多个字符串',
    syntax: 'CONCAT(str1, str2, ...)',
    examples: ['CONCAT([姓], [名])', 'CONCAT("前缀-", [代码])'],
    returnType: 'string',
    parameters: [
      {
        name: 'strings',
        type: 'string',
        required: true,
        description: '要连接的字符串，可以是多个',
      },
    ],
  },
  {
    name: 'UPPER',
    category: 'string',
    description: '转换为大写',
    syntax: 'UPPER(str)',
    examples: ['UPPER([国家代码])', 'UPPER("hello")'],
    returnType: 'string',
    parameters: [
      {
        name: 'str',
        type: 'string',
        required: true,
        description: '要转换的字符串',
      },
    ],
  },
  {
    name: 'LOWER',
    category: 'string',
    description: '转换为小写',
    syntax: 'LOWER(str)',
    examples: ['LOWER([邮箱])', 'LOWER("HELLO")'],
    returnType: 'string',
    parameters: [
      {
        name: 'str',
        type: 'string',
        required: true,
        description: '要转换的字符串',
      },
    ],
  },
  {
    name: 'TRIM',
    category: 'string',
    description: '去除首尾空格',
    syntax: 'TRIM(str)',
    examples: ['TRIM([用户输入])', 'TRIM("  hello  ")'],
    returnType: 'string',
    parameters: [
      {
        name: 'str',
        type: 'string',
        required: true,
        description: '要去除空格的字符串',
      },
    ],
  },
  {
    name: 'LEFT',
    category: 'string',
    description: '从左侧截取字符',
    syntax: 'LEFT(str, length)',
    examples: ['LEFT([手机号], 3)', 'LEFT("Hello", 2)'],
    returnType: 'string',
    parameters: [
      {
        name: 'str',
        type: 'string',
        required: true,
        description: '原始字符串',
      },
      {
        name: 'length',
        type: 'integer',
        required: true,
        description: '要截取的字符数',
      },
    ],
  },
  {
    name: 'RIGHT',
    category: 'string',
    description: '从右侧截取字符',
    syntax: 'RIGHT(str, length)',
    examples: ['RIGHT([电话], 4)', 'RIGHT("Hello", 2)'],
    returnType: 'string',
    parameters: [
      {
        name: 'str',
        type: 'string',
        required: true,
        description: '原始字符串',
      },
      {
        name: 'length',
        type: 'integer',
        required: true,
        description: '要截取的字符数',
      },
    ],
  },
  {
    name: 'SUBSTRING',
    category: 'string',
    description: '截取子字符串',
    syntax: 'SUBSTRING(str, start, length)',
    examples: ['SUBSTRING([身份证], 7, 8)', 'SUBSTRING("Hello", 2, 3)'],
    returnType: 'string',
    parameters: [
      {
        name: 'str',
        type: 'string',
        required: true,
        description: '原始字符串',
      },
      {
        name: 'start',
        type: 'integer',
        required: true,
        description: '起始位置（从 1 开始）',
      },
      {
        name: 'length',
        type: 'integer',
        required: false,
        description: '截取长度，省略则截取到末尾',
      },
    ],
  },
  {
    name: 'REPLACE',
    category: 'string',
    description: '替换字符串',
    syntax: 'REPLACE(str, old, new)',
    examples: ['REPLACE([地址], "路", "道")', 'REPLACE("abc", "b", "B")'],
    returnType: 'string',
    parameters: [
      {
        name: 'str',
        type: 'string',
        required: true,
        description: '原始字符串',
      },
      {
        name: 'old',
        type: 'string',
        required: true,
        description: '要替换的子串',
      },
      {
        name: 'new',
        type: 'string',
        required: true,
        description: '替换后的子串',
      },
    ],
  },
  {
    name: 'LENGTH',
    category: 'string',
    description: '返回字符串长度',
    syntax: 'LENGTH(str)',
    examples: ['LENGTH([备注])', 'LENGTH("Hello")'],
    returnType: 'integer',
    parameters: [
      {
        name: 'str',
        type: 'string',
        required: true,
        description: '要计算长度的字符串',
      },
    ],
  },
  {
    name: 'SPLIT',
    category: 'string',
    description: '分割字符串并返回指定部分',
    syntax: 'SPLIT(str, delimiter, part)',
    examples: ['SPLIT([全名], " ", 1)', 'SPLIT("a,b,c", ",", 2)'],
    returnType: 'string',
    parameters: [
      {
        name: 'str',
        type: 'string',
        required: true,
        description: '要分割的字符串',
      },
      {
        name: 'delimiter',
        type: 'string',
        required: true,
        description: '分隔符',
      },
      {
        name: 'part',
        type: 'integer',
        required: true,
        description: '返回第几部分（从 1 开始）',
      },
    ],
  },

  // ==================== 日期函数 ====================
  {
    name: 'YEAR',
    category: 'date',
    description: '提取年份',
    syntax: 'YEAR(date)',
    examples: ['YEAR([订单日期])', 'YEAR(NOW())'],
    returnType: 'integer',
    parameters: [
      {
        name: 'date',
        type: ['date', 'datetime'],
        required: true,
        description: '日期值',
      },
    ],
  },
  {
    name: 'MONTH',
    category: 'date',
    description: '提取月份',
    syntax: 'MONTH(date)',
    examples: ['MONTH([创建日期])', 'MONTH(NOW())'],
    returnType: 'integer',
    parameters: [
      {
        name: 'date',
        type: ['date', 'datetime'],
        required: true,
        description: '日期值',
      },
    ],
  },
  {
    name: 'DAY',
    category: 'date',
    description: '提取日',
    syntax: 'DAY(date)',
    examples: ['DAY([发货日期])'],
    returnType: 'integer',
    parameters: [
      {
        name: 'date',
        type: ['date', 'datetime'],
        required: true,
        description: '日期值',
      },
    ],
  },
  {
    name: 'WEEK',
    category: 'date',
    description: '提取周数',
    syntax: 'WEEK(date)',
    examples: ['WEEK([订单日期])'],
    returnType: 'integer',
    parameters: [
      {
        name: 'date',
        type: ['date', 'datetime'],
        required: true,
        description: '日期值',
      },
    ],
  },
  {
    name: 'QUARTER',
    category: 'date',
    description: '提取季度',
    syntax: 'QUARTER(date)',
    examples: ['QUARTER([销售日期])'],
    returnType: 'integer',
    parameters: [
      {
        name: 'date',
        type: ['date', 'datetime'],
        required: true,
        description: '日期值',
      },
    ],
  },
  {
    name: 'HOUR',
    category: 'date',
    description: '提取小时',
    syntax: 'HOUR(datetime)',
    examples: ['HOUR([登录时间])'],
    returnType: 'integer',
    parameters: [
      {
        name: 'datetime',
        type: ['datetime', 'time'],
        required: true,
        description: '日期时间值',
      },
    ],
  },
  {
    name: 'MINUTE',
    category: 'date',
    description: '提取分钟',
    syntax: 'MINUTE(datetime)',
    examples: ['MINUTE([创建时间])'],
    returnType: 'integer',
    parameters: [
      {
        name: 'datetime',
        type: ['datetime', 'time'],
        required: true,
        description: '日期时间值',
      },
    ],
  },
  {
    name: 'NOW',
    category: 'date',
    description: '返回当前日期时间',
    syntax: 'NOW()',
    examples: ['NOW()', 'DATEDIFF("day", [创建日期], NOW())'],
    returnType: 'datetime',
    parameters: [],
  },
  {
    name: 'TODAY',
    category: 'date',
    description: '返回当前日期',
    syntax: 'TODAY()',
    examples: ['TODAY()', 'DATEDIFF("day", [到期日], TODAY())'],
    returnType: 'date',
    parameters: [],
  },
  {
    name: 'DATEDIFF',
    category: 'date',
    description: '计算两个日期之间的差值',
    syntax: 'DATEDIFF(unit, start_date, end_date)',
    examples: [
      'DATEDIFF("day", [开始日期], [结束日期])',
      'DATEDIFF("month", [入职日期], NOW())',
    ],
    returnType: 'integer',
    parameters: [
      {
        name: 'unit',
        type: 'string',
        required: true,
        description: '单位: year, quarter, month, week, day, hour, minute, second',
      },
      {
        name: 'start_date',
        type: ['date', 'datetime'],
        required: true,
        description: '开始日期',
      },
      {
        name: 'end_date',
        type: ['date', 'datetime'],
        required: true,
        description: '结束日期',
      },
    ],
  },
  {
    name: 'DATEADD',
    category: 'date',
    description: '日期加减',
    syntax: 'DATEADD(unit, amount, date)',
    examples: [
      'DATEADD("day", 7, [订单日期])',
      'DATEADD("month", -1, NOW())',
    ],
    returnType: 'same_as_input',
    parameters: [
      {
        name: 'unit',
        type: 'string',
        required: true,
        description: '单位: year, quarter, month, week, day, hour, minute, second',
      },
      {
        name: 'amount',
        type: 'integer',
        required: true,
        description: '增加的数量（负数为减少）',
      },
      {
        name: 'date',
        type: ['date', 'datetime'],
        required: true,
        description: '原始日期',
      },
    ],
  },
  {
    name: 'DATETRUNC',
    category: 'date',
    description: '截断日期到指定精度',
    syntax: 'DATETRUNC(unit, date)',
    examples: ['DATETRUNC("month", [订单日期])', 'DATETRUNC("year", NOW())'],
    returnType: 'same_as_input',
    parameters: [
      {
        name: 'unit',
        type: 'string',
        required: true,
        description: '精度: year, quarter, month, week, day, hour, minute',
      },
      {
        name: 'date',
        type: ['date', 'datetime'],
        required: true,
        description: '要截断的日期',
      },
    ],
  },

  // ==================== 逻辑函数 ====================
  {
    name: 'IF',
    category: 'logical',
    description: '条件判断，返回不同值',
    syntax: 'IF(condition, then_value, else_value)',
    examples: [
      'IF([销售额] > 1000, "高", "低")',
      'IF([状态] = "已完成", 1, 0)',
    ],
    returnType: 'string',
    parameters: [
      {
        name: 'condition',
        type: 'boolean',
        required: true,
        description: '条件表达式',
      },
      {
        name: 'then_value',
        type: 'any',
        required: true,
        description: '条件为真时的返回值',
      },
      {
        name: 'else_value',
        type: 'any',
        required: true,
        description: '条件为假时的返回值',
      },
    ],
  },
  {
    name: 'CASE',
    category: 'logical',
    description: '多条件分支判断',
    syntax: 'CASE [field] WHEN value1 THEN result1 ... ELSE default END',
    examples: [
      'CASE [地区] WHEN "华东" THEN "Eastern" WHEN "华西" THEN "Western" ELSE "Other" END',
      'CASE WHEN [金额] > 1000 THEN "大" WHEN [金额] > 100 THEN "中" ELSE "小" END',
    ],
    returnType: 'string',
    parameters: [],
  },
  {
    name: 'COALESCE',
    category: 'logical',
    description: '返回第一个非空值',
    syntax: 'COALESCE(value1, value2, ...)',
    examples: ['COALESCE([手机], [电话], "无")', 'COALESCE([折扣], 0)'],
    returnType: 'same_as_input',
    parameters: [
      {
        name: 'values',
        type: 'any',
        required: true,
        description: '要检查的值列表',
      },
    ],
  },
  {
    name: 'NULLIF',
    category: 'logical',
    description: '如果两值相等则返回 NULL',
    syntax: 'NULLIF(value1, value2)',
    examples: ['NULLIF([除数], 0)', 'NULLIF([状态], "未知")'],
    returnType: 'same_as_input',
    parameters: [
      {
        name: 'value1',
        type: 'any',
        required: true,
        description: '第一个值',
      },
      {
        name: 'value2',
        type: 'any',
        required: true,
        description: '第二个值',
      },
    ],
  },
  {
    name: 'ISNULL',
    category: 'logical',
    description: '检查值是否为空',
    syntax: 'ISNULL(value)',
    examples: ['ISNULL([备注])', 'IF(ISNULL([地址]), "未填写", [地址])'],
    returnType: 'boolean',
    parameters: [
      {
        name: 'value',
        type: 'any',
        required: true,
        description: '要检查的值',
      },
    ],
  },
  {
    name: 'IIF',
    category: 'logical',
    description: 'IF 的简写形式',
    syntax: 'IIF(condition, true_value, false_value)',
    examples: ['IIF([是VIP], "VIP客户", "普通客户")'],
    returnType: 'same_as_input',
    parameters: [
      {
        name: 'condition',
        type: 'boolean',
        required: true,
        description: '条件表达式',
      },
      {
        name: 'true_value',
        type: 'any',
        required: true,
        description: '条件为真时的值',
      },
      {
        name: 'false_value',
        type: 'any',
        required: true,
        description: '条件为假时的值',
      },
    ],
  },
  {
    name: 'AND',
    category: 'logical',
    description: '逻辑与',
    syntax: 'condition1 AND condition2',
    examples: ['[年龄] >= 18 AND [年龄] <= 60'],
    returnType: 'boolean',
    parameters: [],
  },
  {
    name: 'OR',
    category: 'logical',
    description: '逻辑或',
    syntax: 'condition1 OR condition2',
    examples: ['[状态] = "已完成" OR [状态] = "已发货"'],
    returnType: 'boolean',
    parameters: [],
  },
  {
    name: 'NOT',
    category: 'logical',
    description: '逻辑非',
    syntax: 'NOT condition',
    examples: ['NOT ISNULL([邮箱])'],
    returnType: 'boolean',
    parameters: [],
  },

  // ==================== 窗口函数 ====================
  {
    name: 'ROW_NUMBER',
    category: 'window',
    description: '返回行号',
    syntax: 'ROW_NUMBER() OVER (PARTITION BY ... ORDER BY ...)',
    examples: [
      'ROW_NUMBER() OVER (ORDER BY [销售额] DESC)',
      'ROW_NUMBER() OVER (PARTITION BY [类别] ORDER BY [日期])',
    ],
    returnType: 'integer',
    parameters: [],
    isWindow: true,
  },
  {
    name: 'RANK',
    category: 'window',
    description: '返回排名（有并列时跳过序号）',
    syntax: 'RANK() OVER (PARTITION BY ... ORDER BY ...)',
    examples: ['RANK() OVER (ORDER BY [成绩] DESC)'],
    returnType: 'integer',
    parameters: [],
    isWindow: true,
  },
  {
    name: 'DENSE_RANK',
    category: 'window',
    description: '返回排名（有并列时不跳过序号）',
    syntax: 'DENSE_RANK() OVER (PARTITION BY ... ORDER BY ...)',
    examples: ['DENSE_RANK() OVER (PARTITION BY [部门] ORDER BY [工资] DESC)'],
    returnType: 'integer',
    parameters: [],
    isWindow: true,
  },
  {
    name: 'LAG',
    category: 'window',
    description: '获取前一行的值',
    syntax: 'LAG(field, offset, default) OVER (...)',
    examples: [
      'LAG([销售额], 1, 0) OVER (ORDER BY [月份])',
      '[销售额] - LAG([销售额], 1) OVER (ORDER BY [日期])',
    ],
    returnType: 'same_as_input',
    parameters: [
      {
        name: 'field',
        type: 'any',
        required: true,
        description: '要获取的字段',
      },
      {
        name: 'offset',
        type: 'integer',
        required: false,
        description: '偏移行数，默认为 1',
        defaultValue: '1',
      },
      {
        name: 'default',
        type: 'any',
        required: false,
        description: '没有前一行时的默认值',
      },
    ],
    isWindow: true,
  },
  {
    name: 'LEAD',
    category: 'window',
    description: '获取后一行的值',
    syntax: 'LEAD(field, offset, default) OVER (...)',
    examples: ['LEAD([日期], 1) OVER (ORDER BY [日期])'],
    returnType: 'same_as_input',
    parameters: [
      {
        name: 'field',
        type: 'any',
        required: true,
        description: '要获取的字段',
      },
      {
        name: 'offset',
        type: 'integer',
        required: false,
        description: '偏移行数，默认为 1',
        defaultValue: '1',
      },
      {
        name: 'default',
        type: 'any',
        required: false,
        description: '没有后一行时的默认值',
      },
    ],
    isWindow: true,
  },
  {
    name: 'FIRST_VALUE',
    category: 'window',
    description: '获取窗口中的第一个值',
    syntax: 'FIRST_VALUE(field) OVER (...)',
    examples: ['FIRST_VALUE([价格]) OVER (PARTITION BY [类别] ORDER BY [日期])'],
    returnType: 'same_as_input',
    parameters: [
      {
        name: 'field',
        type: 'any',
        required: true,
        description: '要获取的字段',
      },
    ],
    isWindow: true,
  },
  {
    name: 'LAST_VALUE',
    category: 'window',
    description: '获取窗口中的最后一个值',
    syntax: 'LAST_VALUE(field) OVER (...)',
    examples: ['LAST_VALUE([销售额]) OVER (PARTITION BY [地区] ORDER BY [月份])'],
    returnType: 'same_as_input',
    parameters: [
      {
        name: 'field',
        type: 'any',
        required: true,
        description: '要获取的字段',
      },
    ],
    isWindow: true,
  },
  {
    name: 'RUNNING_SUM',
    category: 'window',
    description: '累计求和',
    syntax: 'RUNNING_SUM(field) OVER (...)',
    examples: ['RUNNING_SUM([销售额]) OVER (ORDER BY [日期])'],
    returnType: 'decimal',
    parameters: [
      {
        name: 'field',
        type: ['integer', 'float', 'decimal'],
        required: true,
        description: '要累计求和的字段',
      },
    ],
    isWindow: true,
  },
  {
    name: 'RUNNING_AVG',
    category: 'window',
    description: '累计平均',
    syntax: 'RUNNING_AVG(field) OVER (...)',
    examples: ['RUNNING_AVG([销售额]) OVER (ORDER BY [日期])'],
    returnType: 'decimal',
    parameters: [
      {
        name: 'field',
        type: ['integer', 'float', 'decimal'],
        required: true,
        description: '要累计求均的字段',
      },
    ],
    isWindow: true,
  },

  // ==================== 转换函数 ====================
  {
    name: 'CAST',
    category: 'conversion',
    description: '类型转换',
    syntax: 'CAST(value AS type)',
    examples: [
      'CAST([数量] AS decimal)',
      'CAST([日期] AS string)',
      'CAST("123" AS integer)',
    ],
    returnType: 'string',
    parameters: [
      {
        name: 'value',
        type: 'any',
        required: true,
        description: '要转换的值',
      },
      {
        name: 'type',
        type: 'string',
        required: true,
        description: '目标类型: string, integer, decimal, date, datetime, boolean',
      },
    ],
  },
  {
    name: 'TO_STRING',
    category: 'conversion',
    description: '转换为字符串',
    syntax: 'TO_STRING(value)',
    examples: ['TO_STRING([订单号])', 'TO_STRING([日期])'],
    returnType: 'string',
    parameters: [
      {
        name: 'value',
        type: 'any',
        required: true,
        description: '要转换的值',
      },
    ],
  },
  {
    name: 'TO_NUMBER',
    category: 'conversion',
    description: '转换为数值',
    syntax: 'TO_NUMBER(value)',
    examples: ['TO_NUMBER([金额文本])', 'TO_NUMBER("123.45")'],
    returnType: 'decimal',
    parameters: [
      {
        name: 'value',
        type: ['string', 'integer', 'float', 'decimal'],
        required: true,
        description: '要转换的值',
      },
    ],
  },
  {
    name: 'TO_DATE',
    category: 'conversion',
    description: '转换为日期',
    syntax: 'TO_DATE(value, format)',
    examples: [
      'TO_DATE([日期文本], "YYYY-MM-DD")',
      'TO_DATE("2024-01-15", "YYYY-MM-DD")',
    ],
    returnType: 'date',
    parameters: [
      {
        name: 'value',
        type: 'string',
        required: true,
        description: '要转换的字符串',
      },
      {
        name: 'format',
        type: 'string',
        required: false,
        description: '日期格式，默认为 YYYY-MM-DD',
        defaultValue: 'YYYY-MM-DD',
      },
    ],
  },
];

// ============================================================================
// 辅助函数
// ============================================================================

/**
 * 按分类获取函数列表
 */
export function getFunctionsByCategory(category: FunctionCategory): FunctionDefinition[] {
  return EXPRESSION_FUNCTIONS.filter((f) => f.category === category);
}

/**
 * 搜索函数
 */
export function searchFunctions(query: string): FunctionDefinition[] {
  const lowerQuery = query.toLowerCase();
  return EXPRESSION_FUNCTIONS.filter(
    (f) =>
      f.name.toLowerCase().includes(lowerQuery) ||
      f.description.toLowerCase().includes(lowerQuery)
  );
}

/**
 * 根据名称获取函数定义
 */
export function getFunctionByName(name: string): FunctionDefinition | undefined {
  return EXPRESSION_FUNCTIONS.find(
    (f) => f.name.toLowerCase() === name.toLowerCase()
  );
}

/**
 * 获取所有聚合函数
 */
export function getAggregateFunctions(): FunctionDefinition[] {
  return EXPRESSION_FUNCTIONS.filter((f) => f.isAggregate);
}

/**
 * 获取所有窗口函数
 */
export function getWindowFunctions(): FunctionDefinition[] {
  return EXPRESSION_FUNCTIONS.filter((f) => f.isWindow);
}

/**
 * 生成函数的 Monaco 补全项
 */
export function generateFunctionCompletionItem(
  func: FunctionDefinition
): {
  label: string;
  kind: number;
  insertText: string;
  insertTextRules: number;
  detail: string;
  documentation: string;
} {
  // 生成插入文本（带占位符）
  let insertText = func.name;
  if (func.parameters.length > 0) {
    const params = func.parameters
      .filter((p) => p.required)
      .map((p, i) => `\${${i + 1}:${p.name}}`)
      .join(', ');
    insertText = `${func.name}(${params})`;
  } else if (func.syntax.includes('()')) {
    insertText = `${func.name}()`;
  }

  // 生成文档
  const paramDocs = func.parameters
    .map((p) => `- **${p.name}** (${Array.isArray(p.type) ? p.type.join('|') : p.type}): ${p.description}`)
    .join('\n');

  const documentation = `${func.description}\n\n**语法:** \`${func.syntax}\`\n\n**参数:**\n${paramDocs || '无'}\n\n**示例:**\n${func.examples.map((e) => `- \`${e}\``).join('\n')}`;

  return {
    label: func.name,
    kind: 1, // Function kind in Monaco
    insertText,
    insertTextRules: 4, // InsertAsSnippet
    detail: `${getCategoryLabel(func.category)} - ${func.description}`,
    documentation,
  };
}

/**
 * 获取分类的中文标签
 */
export function getCategoryLabel(category: FunctionCategory): string {
  const categoryInfo = FUNCTION_CATEGORIES.find((c) => c.id === category);
  return categoryInfo?.name || category;
}

/**
 * 获取所有函数名称（用于语法高亮）
 */
export function getAllFunctionNames(): string[] {
  return EXPRESSION_FUNCTIONS.map((f) => f.name);
}

export default EXPRESSION_FUNCTIONS;
