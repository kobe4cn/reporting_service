/**
 * validation 工具函数测试
 */

import { describe, it, expect } from 'vitest';
import {
  isEmail,
  isUrl,
  isPhone,
  isEmpty,
  isValidPassword,
  isValidUsername,
  isNumber,
  isInteger,
  isPositiveNumber,
  isInRange,
  validateRequired,
  validateMinLength,
  validateMaxLength,
  validatePattern,
  composeValidators,
} from '../validation';

describe('validation utils', () => {
  describe('isEmail', () => {
    it('有效邮箱应该返回 true', () => {
      expect(isEmail('test@example.com')).toBe(true);
      expect(isEmail('user.name@domain.co.uk')).toBe(true);
      expect(isEmail('user+tag@example.org')).toBe(true);
    });

    it('无效邮箱应该返回 false', () => {
      expect(isEmail('')).toBe(false);
      expect(isEmail('test')).toBe(false);
      expect(isEmail('test@')).toBe(false);
      expect(isEmail('@example.com')).toBe(false);
      expect(isEmail('test@example')).toBe(false);
    });
  });

  describe('isUrl', () => {
    it('有效 URL 应该返回 true', () => {
      expect(isUrl('https://example.com')).toBe(true);
      expect(isUrl('http://localhost:3000')).toBe(true);
      expect(isUrl('https://example.com/path?query=1')).toBe(true);
    });

    it('无效 URL 应该返回 false', () => {
      expect(isUrl('')).toBe(false);
      expect(isUrl('example.com')).toBe(false);
      expect(isUrl('not a url')).toBe(false);
    });
  });

  describe('isPhone', () => {
    it('有效中国手机号应该返回 true', () => {
      expect(isPhone('13812345678')).toBe(true);
      expect(isPhone('15912345678')).toBe(true);
      expect(isPhone('18812345678')).toBe(true);
    });

    it('无效手机号应该返回 false', () => {
      expect(isPhone('')).toBe(false);
      expect(isPhone('12345678901')).toBe(false);
      expect(isPhone('1381234567')).toBe(false);
      expect(isPhone('138123456789')).toBe(false);
    });
  });

  describe('isEmpty', () => {
    it('空值应该返回 true', () => {
      expect(isEmpty('')).toBe(true);
      expect(isEmpty(null)).toBe(true);
      expect(isEmpty(undefined)).toBe(true);
      expect(isEmpty([])).toBe(true);
      expect(isEmpty({})).toBe(true);
    });

    it('非空值应该返回 false', () => {
      expect(isEmpty('hello')).toBe(false);
      expect(isEmpty(0)).toBe(false);
      expect(isEmpty([1])).toBe(false);
      expect(isEmpty({ a: 1 })).toBe(false);
    });

    it('只有空格的字符串应该返回 true', () => {
      expect(isEmpty('   ')).toBe(true);
    });
  });

  describe('isValidPassword', () => {
    it('有效密码应该返回 true', () => {
      expect(isValidPassword('Password123')).toBe(true);
      expect(isValidPassword('MyP@ssw0rd!')).toBe(true);
    });

    it('太短的密码应该返回 false', () => {
      expect(isValidPassword('Pass1')).toBe(false);
    });

    it('没有数字的密码应该返回 false', () => {
      expect(isValidPassword('PasswordOnly')).toBe(false);
    });

    it('没有字母的密码应该返回 false', () => {
      expect(isValidPassword('12345678')).toBe(false);
    });
  });

  describe('isValidUsername', () => {
    it('有效用户名应该返回 true', () => {
      expect(isValidUsername('user123')).toBe(true);
      expect(isValidUsername('test_user')).toBe(true);
      expect(isValidUsername('user-name')).toBe(true);
    });

    it('太短的用户名应该返回 false', () => {
      expect(isValidUsername('ab')).toBe(false);
    });

    it('包含特殊字符的用户名应该返回 false', () => {
      expect(isValidUsername('user@name')).toBe(false);
      expect(isValidUsername('user name')).toBe(false);
    });
  });

  describe('isNumber', () => {
    it('数字应该返回 true', () => {
      expect(isNumber(123)).toBe(true);
      expect(isNumber(0)).toBe(true);
      expect(isNumber(-123)).toBe(true);
      expect(isNumber(123.45)).toBe(true);
    });

    it('非数字应该返回 false', () => {
      expect(isNumber(NaN)).toBe(false);
      expect(isNumber(Infinity)).toBe(false);
      expect(isNumber('123' as unknown as number)).toBe(false);
    });
  });

  describe('isInteger', () => {
    it('整数应该返回 true', () => {
      expect(isInteger(123)).toBe(true);
      expect(isInteger(0)).toBe(true);
      expect(isInteger(-123)).toBe(true);
    });

    it('小数应该返回 false', () => {
      expect(isInteger(123.45)).toBe(false);
    });
  });

  describe('isPositiveNumber', () => {
    it('正数应该返回 true', () => {
      expect(isPositiveNumber(1)).toBe(true);
      expect(isPositiveNumber(0.5)).toBe(true);
    });

    it('零和负数应该返回 false', () => {
      expect(isPositiveNumber(0)).toBe(false);
      expect(isPositiveNumber(-1)).toBe(false);
    });
  });

  describe('isInRange', () => {
    it('在范围内应该返回 true', () => {
      expect(isInRange(5, 1, 10)).toBe(true);
      expect(isInRange(1, 1, 10)).toBe(true);
      expect(isInRange(10, 1, 10)).toBe(true);
    });

    it('超出范围应该返回 false', () => {
      expect(isInRange(0, 1, 10)).toBe(false);
      expect(isInRange(11, 1, 10)).toBe(false);
    });
  });

  describe('validateRequired', () => {
    it('有值时应该返回 undefined', () => {
      expect(validateRequired('hello')).toBeUndefined();
      expect(validateRequired(123)).toBeUndefined();
    });

    it('空值时应该返回错误消息', () => {
      expect(validateRequired('')).toBe('此字段为必填项');
      expect(validateRequired(null)).toBe('此字段为必填项');
    });

    it('应该支持自定义错误消息', () => {
      expect(validateRequired('', '请输入内容')).toBe('请输入内容');
    });
  });

  describe('validateMinLength', () => {
    it('长度足够时应该返回 undefined', () => {
      expect(validateMinLength('hello', 3)).toBeUndefined();
      expect(validateMinLength('hello', 5)).toBeUndefined();
    });

    it('长度不足时应该返回错误消息', () => {
      expect(validateMinLength('hi', 3)).toContain('至少');
    });
  });

  describe('validateMaxLength', () => {
    it('长度不超过时应该返回 undefined', () => {
      expect(validateMaxLength('hello', 10)).toBeUndefined();
      expect(validateMaxLength('hello', 5)).toBeUndefined();
    });

    it('长度超过时应该返回错误消息', () => {
      expect(validateMaxLength('hello world', 5)).toContain('最多');
    });
  });

  describe('validatePattern', () => {
    it('匹配时应该返回 undefined', () => {
      expect(validatePattern('abc123', /^[a-z0-9]+$/)).toBeUndefined();
    });

    it('不匹配时应该返回错误消息', () => {
      expect(validatePattern('ABC', /^[a-z]+$/)).toBe('格式不正确');
    });

    it('应该支持自定义错误消息', () => {
      expect(validatePattern('ABC', /^[a-z]+$/, '只能包含小写字母')).toBe('只能包含小写字母');
    });
  });

  describe('composeValidators', () => {
    it('所有验证通过时应该返回 undefined', () => {
      const validators = [
        (v: string) => validateRequired(v),
        (v: string) => validateMinLength(v, 3),
      ];

      expect(composeValidators('hello', validators)).toBeUndefined();
    });

    it('第一个失败的验证应该返回错误', () => {
      const validators = [
        (v: string) => validateRequired(v),
        (v: string) => validateMinLength(v, 10),
      ];

      expect(composeValidators('hello', validators)).toContain('至少');
    });

    it('空验证器列表应该返回 undefined', () => {
      expect(composeValidators('hello', [])).toBeUndefined();
    });
  });
});
