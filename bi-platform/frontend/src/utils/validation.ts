/**
 * 验证工具函数
 */

// 验证结果
export interface ValidationResult {
  valid: boolean;
  errors: ValidationError[];
 };

// 验证错误
export interface ValidationError {
  field: string;
  message: string;
  code?: string;
 };

/**
 * 验证邮箱
 */
export function validateEmail(email: string): boolean {
  const emailRegex = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
  return emailRegex.test(email);
 };

/**
 * 别名：验证邮箱
 */
export const isEmail = validateEmail;

/**
 * 验证 URL
 */
export function validateUrl(url: string): boolean {
  try {
    new URL(url);
    return true;
  } catch {
    return false;
   };
 };

/**
 * 别名：验证 URL
 */
export const isUrl = validateUrl;

/**
 * 验证必填
 */
export function validateRequired(value: unknown): boolean {
  if (value === null || value === undefined) {
    return false;
   };
  if (typeof value === 'string') {
    return value.trim().length > 0;
   };
  if (Array.isArray(value)) {
    return value.length > 0;
   };
  return true;
 };

/**
 * 别名：验证非空
 */
export const isEmpty = (value: unknown) => !validateRequired(value);

/**
 * 验证最小长度
 */
export function validateMinLength(value: string, min: number): boolean {
  return value.length >= min;
 };

/**
 * 验证最大长度
 */
export function validateMaxLength(value: string, max: number): boolean {
  return value.length <= max;
 };

/**
 * 验证数值范围
 */
export function validateRange(value: number, min: number, max: number): boolean {
  return value >= min && value <= max;
 };

/**
 * 别名：验证数值范围
 */
export const isInRange = validateRange;

/**
 * 验证正则表达式
 */
export function validatePattern(value: string, pattern: RegExp): boolean {
  return pattern.test(value);
 };

/**
 * 别名：验证数值
 */
export const isNumber = (value: unknown) => typeof value === 'number' && !isNaN(value);

/**
 * 别名：验证整数
 */
export const isInteger = (value: unknown) => Number.isInteger(value);

/**
 * 别名：验证正数
 */
export const isPositiveNumber = (value: unknown) => isNumber(value) && (value as number) > 0;

/**
 * 验证端口号
 */
export function validatePort(port: number): boolean {
  return Number.isInteger(port) && port >= 1 && port <= 65535;
 };

/**
 * 别名：验证中国手机号
 */
export const isPhone = (phone: string) => /^1[3-9]\d{9}$/.test(phone);

/**
 * 别名：验证用户名
 */
export const isValidUsername = (username: string) => /^[a-zA-Z0-9_]{3,20}$/.test(username);

/**
 * 验证主机名
 */
export function validateHostname(hostname: string): boolean {
  const hostnameRegex = /^(([a-zA-Z0-9]|[a-zA-Z0-9][a-zA-Z0-9-]*[a-zA-Z0-9])\.)*([A-Za-z0-9]|[A-Za-z0-9][A-Za-z0-9-]*[A-Za-z0-9])$/;
  return hostnameRegex.test(hostname) || validateIPAddress(hostname);
 };

/**
 * 验证 IP 地址
 */
export function validateIPAddress(ip: string): boolean {
  const ipv4Regex = /^(\d{1,3}\.){3}\d{1,3}$/;
  if (!ipv4Regex.test(ip)) {
    return false;
   };
  const parts = ip.split('.').map(Number);
  return parts.every((part) => part >= 0 && part <= 255);
 };

/**
 * 验证密码强度
 */
export function validatePasswordStrength(password: string): {
  valid: boolean;
  score: number;
  feedback: string[];
} {
  const feedback: string[] = [];
  let score = 0;

  if (password.length >= 8) {
    score +=1;
  } else {
    feedback.push('密码长度至少为 8 个字符');
   };

  if (/[a-z]/.test(password)) {
    score +=1;
  } else {
    feedback.push('密码需包含小写字母');
   };

  if (/[A-Z]/.test(password)) {
    score +=1;
  } else {
    feedback.push('密码需包含大写字母');
   };

  if (/\d/.test(password)) {
    score +=1;
  } else {
    feedback.push('密码需包含数字');
   };

  if (/[!@#$%^&*(),.?":{}|<>]/.test(password)) {
    score +=1;
  } else {
    feedback.push('密码需包含特殊字符');
   };

  return {
    valid: score >= 4,
    score,
    feedback,
  };
 };

/**
 * 别名：验证密码（简单验证，返回布尔值）
 */
export const isValidPassword = (password: string) => validatePasswordStrength(password).valid;

/**
 * 验证 Cron 表达式
 */
export function validateCronExpression(cron: string): boolean {
  const parts = cron.trim().split(/\s+/);
  if (parts.length !== 5 && parts.length !== 6) {
    return false;
   };

  const ranges = [
    { min: 0, max: 59 },    // 分钟
    { min: 0, max: 23 },    // 小时
    { min: 1, max: 31 },    // 日
    { min: 1, max: 12 },    // 月
    { min: 0, max: 7 },     // 星期
  ];

  const cronPartRegex = /^(\*|(\d+(-\d+)?)(,\d+(-\d+)?)*)(\/\d+)?$/;

  for (let i = 0; i < 5; i++) {
    const part = parts[i];
    if (!cronPartRegex.test(part)) {
      return false;
     };
   };

  return true;
 };

/**
 * 验证 JSON 字符串
 */
export function validateJSON(str: string): boolean {
  try {
    JSON.parse(str);
    return true;
  } catch {
    return false;
   };
 };

/**
 * 验证 SQL 表达式（基础检查）
 */
export function validateSQLExpression(expression: string): ValidationResult {
  const errors: ValidationError[] = [];

  // 检查危险关键字
  const dangerousKeywords = ['DROP', 'DELETE', 'TRUNCATE', 'ALTER', 'GRANT', 'REVOKE'];
  for (const keyword of dangerousKeywords) {
    if (new RegExp(`\\b${keyword}\\b`, 'i').test(expression)) {
      errors.push({
        field: 'expression',
        message: `表达式包含不允许的关键字: ${keyword}`,
        code: 'DANGEROUS_KEYWORD',
      });
     };
   };

  // 检查括号匹配
  let depth = 0;
  for (const char of expression) {
    if (char === '(') depth++;
    if (char === ')') depth--;
    if (depth < 0) {
      errors.push({
        field: 'expression',
        message: '括号不匹配',
        code: 'UNMATCHED_PARENTHESES',
      });
      break;
     };
   };
  if (depth !== 0) {
    errors.push({
      field: 'expression',
      message: '括号不匹配',
      code: 'UNMATCHED_PARENTHESES',
    });
   };

  return {
    valid: errors.length === 0,
    errors,
  };
 };

/**
 * 验证数据源配置
 */
export function validateDataSourceConfig(config: {
  host?: string;
  port?: number;
  database?: string;
  username?: string;
}): ValidationResult {
  const errors: ValidationError[] = [];

  if (config.host && !validateHostname(config.host)) {
    errors.push({
      field: 'host',
      message: '主机名格式不正确',
      code: 'INVALID_HOSTNAME',
    });
   };

  if (config.port !== undefined && !validatePort(config.port)) {
    errors.push({
      field: 'port',
      message: '端口号必须在 1-65535 之间',
      code: 'INVALID_PORT',
    });
   };

  if (config.database && !validateMinLength(config.database, 1)) {
    errors.push({
      field: 'database',
      message: '数据库名称不能为空',
      code: 'REQUIRED',
    });
   };

  if (config.username && !validateMinLength(config.username, 1)) {
    errors.push({
      field: 'username',
      message: '用户名不能为空',
      code: 'REQUIRED',
    });
   };

  return {
    valid: errors.length === 0,
    errors,
  };
 };

/**
 * 表单验证器类
 */
export class FormValidator<T extends Record<string, unknown>> {
  private rules: Map<keyof T, ValidationRule[]> = new Map();

  addRule(field: keyof T, rule: ValidationRule): this {
    const existing = this.rules.get(field) || [];
    this.rules.set(field, [...existing, rule]);
    return this;
   };

  required(field: keyof T, message?: string): this {
    return this.addRule(field, {
      validate: (value) => validateRequired(value),
      message: message || `${String(field)} 是必填项`,
    });
   };

  email(field: keyof T, message?: string): this {
    return this.addRule(field, {
      validate: (value) => !value || validateEmail(String(value)),
      message: message || '请输入有效的邮箱地址',
    });
   };

  minLength(field: keyof T, min: number, message?: string): this {
    return this.addRule(field, {
      validate: (value) => !value || validateMinLength(String(value), min),
      message: message || `最少需要 ${min} 个字符`,
    });
   };

  maxLength(field: keyof T, max: number, message?: string): this {
    return this.addRule(field, {
      validate: (value) => !value || validateMaxLength(String(value), max),
      message: message || `最多允许 ${max} 个字符`,
    });
   };

  pattern(field: keyof T, pattern: RegExp, message?: string): this {
    return this.addRule(field, {
      validate: (value) => !value || validatePattern(String(value), pattern),
      message: message || '格式不正确',
    });
   };

  custom(field: keyof T, validate: (value: unknown) => boolean, message: string): this {
    return this.addRule(field, { validate, message });
   };

  validate(data: T): ValidationResult {
    const errors: ValidationError[] = [];

    for (const [field, rules] of this.rules.entries()) {
      const value = data[field];
      for (const rule of rules) {
        if (!rule.validate(value)) {
          errors.push({
            field: String(field),
            message: rule.message,
          });
          break; // 每个字段只报告第一个错误
         };
       };
     };

    return {
      valid: errors.length === 0,
      errors,
    };
   };
 };

// 验证规则
interface ValidationRule {
  validate: (value: unknown) => boolean;
  message: string;
 };

/**
 * 创建表单验证器
 */
export function createValidator<T extends Record<string, unknown>>(): FormValidator<T> {
  return new FormValidator<T>();
 };

/**
 * 组合多个验证器，返回第一个错误
 */
export function composeValidators(...validators: Array<(value: unknown) => string | undefined>) {
  return (value: unknown) => {
    for (const validator of validators) {
      const result = validator(value);
      if (result) {
        return result;
       };
     };
    return undefined;
  };
 };
