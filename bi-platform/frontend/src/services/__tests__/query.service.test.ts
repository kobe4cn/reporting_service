/**
 * query.service 测试
 */

import { describe, it, expect, vi, beforeEach } from 'vitest';
import axios from 'axios';
import {
  executeQuery,
  validateQuery,
  getQueryHistory,
  saveQuery,
  getSavedQueries,
  deleteQuery,
  formatSQL,
} from '../query.service';
import type { QueryRequest, QueryResult, SavedQuery } from '@/types';

// Mock axios
vi.mock('axios', () => ({
  default: {
    get: vi.fn(),
    post: vi.fn(),
    put: vi.fn(),
    delete: vi.fn(),
  },
}));

describe('query.service', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  describe('executeQuery', () => {
    it('应该执行 SQL 查询', async () => {
      const mockResult: QueryResult = {
        columns: [
          { name: 'id', type: 'integer' },
          { name: 'name', type: 'varchar' },
        ],
        rows: [
          [1, 'Product A'],
          [2, 'Product B'],
        ],
        rowCount: 2,
        executionTime: 0.125,
        truncated: false,
      };

      vi.mocked(axios.post).mockResolvedValue({ data: mockResult });

      const request: QueryRequest = {
        dataSourceId: 'ds-1',
        sql: 'SELECT id, name FROM products LIMIT 10',
      };

      const result = await executeQuery(request);

      expect(axios.post).toHaveBeenCalledWith('/api/v1/query/execute', request);
      expect(result).toEqual(mockResult);
    });

    it('应该支持查询参数', async () => {
      const mockResult: QueryResult = {
        columns: [{ name: 'id', type: 'integer' }],
        rows: [[1]],
        rowCount: 1,
        executionTime: 0.05,
        truncated: false,
      };

      vi.mocked(axios.post).mockResolvedValue({ data: mockResult });

      const request: QueryRequest = {
        dataSourceId: 'ds-1',
        sql: 'SELECT id FROM products WHERE category = $1',
        parameters: ['electronics'],
      };

      await executeQuery(request);

      expect(axios.post).toHaveBeenCalledWith('/api/v1/query/execute', {
        dataSourceId: 'ds-1',
        sql: 'SELECT id FROM products WHERE category = $1',
        parameters: ['electronics'],
      });
    });

    it('语法错误应该返回错误', async () => {
      vi.mocked(axios.post).mockRejectedValue({
        response: {
          status: 400,
          data: { message: 'Syntax error near "SELCT"' },
        },
      });

      const request: QueryRequest = {
        dataSourceId: 'ds-1',
        sql: 'SELCT * FROM products',
      };

      await expect(executeQuery(request)).rejects.toThrow();
    });
  });

  describe('validateQuery', () => {
    it('有效查询应该返回 valid: true', async () => {
      vi.mocked(axios.post).mockResolvedValue({
        data: { valid: true, errors: [] },
      });

      const result = await validateQuery('ds-1', 'SELECT * FROM users');

      expect(axios.post).toHaveBeenCalledWith('/api/v1/query/validate', {
        dataSourceId: 'ds-1',
        sql: 'SELECT * FROM users',
      });
      expect(result.valid).toBe(true);
    });

    it('无效查询应该返回错误信息', async () => {
      vi.mocked(axios.post).mockResolvedValue({
        data: {
          valid: false,
          errors: [{ line: 1, column: 1, message: 'Unknown keyword "SELCT"' }],
        },
      });

      const result = await validateQuery('ds-1', 'SELCT * FROM users');

      expect(result.valid).toBe(false);
      expect(result.errors.length).toBeGreaterThan(0);
    });
  });

  describe('getQueryHistory', () => {
    it('应该获取查询历史', async () => {
      const mockHistory = {
        items: [
          { id: 'q1', sql: 'SELECT * FROM users', executedAt: new Date().toISOString() },
          { id: 'q2', sql: 'SELECT * FROM orders', executedAt: new Date().toISOString() },
        ],
        total: 2,
      };

      vi.mocked(axios.get).mockResolvedValue({ data: mockHistory });

      const result = await getQueryHistory('ds-1');

      expect(axios.get).toHaveBeenCalledWith('/api/v1/query/history', {
        params: { dataSourceId: 'ds-1' },
      });
      expect(result.items).toHaveLength(2);
    });

    it('应该支持分页', async () => {
      vi.mocked(axios.get).mockResolvedValue({ data: { items: [], total: 0 } });

      await getQueryHistory('ds-1', { page: 2, pageSize: 10 });

      expect(axios.get).toHaveBeenCalledWith('/api/v1/query/history', {
        params: { dataSourceId: 'ds-1', page: 2, pageSize: 10 },
      });
    });
  });

  describe('saveQuery', () => {
    it('应该保存查询', async () => {
      const mockSavedQuery: SavedQuery = {
        id: 'sq-1',
        name: 'My Query',
        description: 'A test query',
        dataSourceId: 'ds-1',
        sql: 'SELECT * FROM users',
        createdBy: 'user-1',
        createdAt: new Date().toISOString(),
        updatedAt: new Date().toISOString(),
      };

      vi.mocked(axios.post).mockResolvedValue({ data: mockSavedQuery });

      const result = await saveQuery({
        name: 'My Query',
        description: 'A test query',
        dataSourceId: 'ds-1',
        sql: 'SELECT * FROM users',
      });

      expect(axios.post).toHaveBeenCalledWith('/api/v1/query/saved', {
        name: 'My Query',
        description: 'A test query',
        dataSourceId: 'ds-1',
        sql: 'SELECT * FROM users',
      });
      expect(result.id).toBe('sq-1');
    });
  });

  describe('getSavedQueries', () => {
    it('应该获取已保存的查询列表', async () => {
      const mockQueries = {
        items: [
          { id: 'sq-1', name: 'Query 1', sql: 'SELECT 1' },
          { id: 'sq-2', name: 'Query 2', sql: 'SELECT 2' },
        ],
        total: 2,
      };

      vi.mocked(axios.get).mockResolvedValue({ data: mockQueries });

      const result = await getSavedQueries();

      expect(axios.get).toHaveBeenCalledWith('/api/v1/query/saved');
      expect(result.items).toHaveLength(2);
    });
  });

  describe('deleteQuery', () => {
    it('应该删除已保存的查询', async () => {
      vi.mocked(axios.delete).mockResolvedValue({ data: {} });

      await deleteQuery('sq-1');

      expect(axios.delete).toHaveBeenCalledWith('/api/v1/query/saved/sq-1');
    });
  });

  describe('formatSQL', () => {
    it('应该格式化 SQL', async () => {
      vi.mocked(axios.post).mockResolvedValue({
        data: { formatted: 'SELECT\n  *\nFROM\n  users' },
      });

      const result = await formatSQL('SELECT * FROM users');

      expect(axios.post).toHaveBeenCalledWith('/api/v1/query/format', {
        sql: 'SELECT * FROM users',
      });
      expect(result.formatted).toContain('SELECT');
    });
  });
});
