/**
 * RestConnectorWizard 组件测试
 * 测试 REST API 数据源配置向导
 */

import React from 'react';
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import RestConnectorWizard from '../RestConnectorWizard';
import type {
  RestConnectorConfig,
  RestAuthConfig,
  RestConnectorWizardProps,
} from '../RestConnectorWizard';

// Mock Cloudscape components
vi.mock('@cloudscape-design/components', () => ({
  Wizard: ({ steps, activeStepIndex, onNavigate, onSubmit, onCancel, i18nStrings }: any) => (
    <div data-testid="wizard">
      <div data-testid="wizard-step">{steps[activeStepIndex]?.title}</div>
      <div data-testid="wizard-description">{steps[activeStepIndex]?.description}</div>
      <div data-testid="wizard-content">{steps[activeStepIndex]?.content}</div>
      <button
        data-testid="wizard-prev"
        onClick={() => onNavigate({ detail: { requestedStepIndex: Math.max(0, activeStepIndex - 1) } })}
      >
        {i18nStrings?.previousButton || 'Previous'}
      </button>
      <button
        data-testid="wizard-next"
        onClick={() => onNavigate({ detail: { requestedStepIndex: Math.min(steps.length - 1, activeStepIndex + 1) } })}
      >
        {i18nStrings?.nextButton || 'Next'}
      </button>
      <button data-testid="wizard-submit" onClick={onSubmit}>
        {i18nStrings?.submitButton || 'Submit'}
      </button>
      <button data-testid="wizard-cancel" onClick={onCancel}>
        {i18nStrings?.cancelButton || 'Cancel'}
      </button>
    </div>
  ),
  Container: ({ children, header }: any) => (
    <div data-testid="container">
      <div data-testid="container-header">{header}</div>
      {children}
    </div>
  ),
  Header: ({ children, variant, actions }: any) => (
    <div data-testid={`header-${variant || 'default'}`}>
      {children}
      {actions && <div data-testid="header-actions">{actions}</div>}
    </div>
  ),
  SpaceBetween: ({ children, direction, size }: any) => (
    <div data-testid={`space-between-${direction || 'vertical'}`}>{children}</div>
  ),
  FormField: ({ children, label, description, constraintText, errorText }: any) => (
    <div data-testid={`form-field-${label?.toString().toLowerCase().replace(/[\s（）()]/g, '-')}`}>
      <label>{label}</label>
      {description && <span data-testid="description">{description}</span>}
      {constraintText && <span data-testid="constraint">{constraintText}</span>}
      {children}
      {errorText && <span data-testid="error-text">{errorText}</span>}
    </div>
  ),
  Input: ({ value, onChange, placeholder, type, disabled }: any) => (
    <input
      data-testid={`input-${type || 'text'}`}
      value={value || ''}
      onChange={(e) => onChange?.({ detail: { value: e.target.value } })}
      placeholder={placeholder}
      type={type || 'text'}
      disabled={disabled}
    />
  ),
  Select: ({ selectedOption, onChange, options, placeholder }: any) => (
    <select
      data-testid="select"
      value={selectedOption?.value || ''}
      onChange={(e) => {
        const option = options?.find((o: any) => o.value === e.target.value);
        onChange?.({ detail: { selectedOption: option } });
      }}
    >
      <option value="">{placeholder || 'Select...'}</option>
      {options?.map((opt: any) => (
        <option key={opt.value} value={opt.value}>
          {opt.label}
        </option>
      ))}
    </select>
  ),
  Toggle: ({ checked, onChange, children }: any) => (
    <label>
      <input
        type="checkbox"
        data-testid="toggle"
        checked={checked || false}
        onChange={(e) => onChange?.({ detail: { checked: e.target.checked } })}
      />
      {children}
    </label>
  ),
  Box: ({ children, textAlign, padding, color, float, variant }: any) => (
    <div data-testid={`box-${variant || 'default'}`}>{children}</div>
  ),
  Button: ({ children, onClick, variant, disabled, loading, iconName }: any) => (
    <button
      data-testid={`button-${variant || 'normal'}-${iconName || children?.toString().toLowerCase().replace(/\s+/g, '-')}`}
      onClick={onClick}
      disabled={disabled || loading}
    >
      {loading ? 'Loading...' : children}
    </button>
  ),
  AttributeEditor: ({ items, onAddButtonClick, onRemoveButtonClick, definition, addButtonText, empty }: any) => (
    <div data-testid="attribute-editor">
      {(!items || items.length === 0) && <div data-testid="empty">{empty}</div>}
      {items?.map((item: any, index: number) => (
        <div key={index} data-testid={`attribute-item-${index}`}>
          {definition?.map((def: any, defIndex: number) => (
            <span key={defIndex}>{def.control?.(item, index)}</span>
          ))}
          <button
            data-testid={`remove-item-${index}`}
            onClick={() => onRemoveButtonClick?.({ detail: { itemIndex: index } })}
          >
            Remove
          </button>
        </div>
      ))}
      <button data-testid="add-attribute" onClick={onAddButtonClick}>
        {addButtonText || 'Add'}
      </button>
    </div>
  ),
  Textarea: ({ value, onChange, placeholder }: any) => (
    <textarea
      data-testid="textarea"
      value={value || ''}
      onChange={(e) => onChange?.({ detail: { value: e.target.value } })}
      placeholder={placeholder}
    />
  ),
  Alert: ({ type, children }: any) => <div data-testid={`alert-${type}`}>{children}</div>,
  StatusIndicator: ({ type, children }: any) => <span data-testid={`status-${type}`}>{children}</span>,
  ColumnLayout: ({ children, columns, variant }: any) => (
    <div data-testid={`column-layout-${columns || 1}`}>{children}</div>
  ),
  Tiles: ({ items, value, onChange }: any) => (
    <div data-testid="tiles">
      {items?.map((item: any) => (
        <button
          key={item.value}
          data-testid={`tile-${item.value}`}
          onClick={() => onChange?.({ detail: { value: item.value } })}
          className={value === item.value ? 'selected' : ''}
        >
          {item.label}
        </button>
      ))}
    </div>
  ),
  RadioGroup: ({ items, value, onChange }: any) => (
    <div data-testid="radio-group">
      {items?.map((item: any) => (
        <label key={item.value}>
          <input
            type="radio"
            data-testid={`radio-${item.value}`}
            checked={value === item.value}
            onChange={() => onChange?.({ detail: { value: item.value } })}
          />
          {item.label}
        </label>
      ))}
    </div>
  ),
  ExpandableSection: ({ children, headerText, variant }: any) => (
    <div data-testid={`expandable-${headerText?.toLowerCase().replace(/[\s（）()]/g, '-')}`}>
      <div data-testid="expandable-header">{headerText}</div>
      <div data-testid="expandable-content">{children}</div>
    </div>
  ),
  Table: ({ items, columnDefinitions, header, empty, variant }: any) => (
    <div data-testid="table">
      {header}
      {(!items || items.length === 0) ? (
        <div data-testid="table-empty">{empty}</div>
      ) : (
        <table>
          <tbody>
            {items?.map((item: any, i: number) => (
              <tr key={i} data-testid={`row-${i}`}>
                {columnDefinitions?.map((col: any, j: number) => (
                  <td key={j} data-testid={`cell-${i}-${j}`}>
                    {col.cell?.(item)}
                  </td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  ),
  Modal: ({ visible, children, header, footer, onDismiss, size }: any) =>
    visible ? (
      <div data-testid="modal">
        <div data-testid="modal-header">{header}</div>
        <div data-testid="modal-content">{children}</div>
        <div data-testid="modal-footer">{footer}</div>
        <button data-testid="modal-close" onClick={onDismiss}>
          Close
        </button>
      </div>
    ) : null,
  Grid: ({ children }: any) => <div data-testid="grid">{children}</div>,
}));

describe('RestConnectorWizard', () => {
  const mockOnComplete = vi.fn();
  const mockOnCancel = vi.fn();
  const mockOnTestConnection = vi.fn();

  const defaultProps: RestConnectorWizardProps = {
    onComplete: mockOnComplete,
    onCancel: mockOnCancel,
  };

  beforeEach(() => {
    vi.clearAllMocks();
  });

  describe('rendering', () => {
    it('renders wizard component', () => {
      render(<RestConnectorWizard {...defaultProps} />);

      expect(screen.getByTestId('wizard')).toBeInTheDocument();
    });

    it('shows first step on initial render', () => {
      render(<RestConnectorWizard {...defaultProps} />);

      expect(screen.getByTestId('wizard-step')).toHaveTextContent('基础配置');
    });

    it('renders step description', () => {
      render(<RestConnectorWizard {...defaultProps} />);

      expect(screen.getByTestId('wizard-description')).toHaveTextContent('配置 API 基础 URL 和全局设置');
    });

    it('renders with initial config', () => {
      const initialConfig: Partial<RestConnectorConfig> = {
        baseUrl: 'https://api.example.com',
        auth: { type: 'bearer', token: 'test-token' },
      };

      render(<RestConnectorWizard {...defaultProps} initialConfig={initialConfig} />);

      expect(screen.getByTestId('wizard')).toBeInTheDocument();
    });
  });

  describe('navigation', () => {
    it('navigates to next step', () => {
      render(<RestConnectorWizard {...defaultProps} />);

      fireEvent.click(screen.getByTestId('wizard-next'));

      expect(screen.getByTestId('wizard-step')).toHaveTextContent('认证配置');
    });

    it('navigates through all steps', () => {
      render(<RestConnectorWizard {...defaultProps} />);

      // Step 1 -> Step 2
      fireEvent.click(screen.getByTestId('wizard-next'));
      expect(screen.getByTestId('wizard-step')).toHaveTextContent('认证配置');

      // Step 2 -> Step 3
      fireEvent.click(screen.getByTestId('wizard-next'));
      expect(screen.getByTestId('wizard-step')).toHaveTextContent('端点配置');

      // Step 3 -> Step 4
      fireEvent.click(screen.getByTestId('wizard-next'));
      expect(screen.getByTestId('wizard-step')).toHaveTextContent('测试连接');
    });

    it('navigates to previous step', () => {
      render(<RestConnectorWizard {...defaultProps} />);

      // 先前进
      fireEvent.click(screen.getByTestId('wizard-next'));
      expect(screen.getByTestId('wizard-step')).toHaveTextContent('认证配置');

      // 再后退
      fireEvent.click(screen.getByTestId('wizard-prev'));
      expect(screen.getByTestId('wizard-step')).toHaveTextContent('基础配置');
    });

    it('calls onCancel when cancelled', () => {
      render(<RestConnectorWizard {...defaultProps} />);

      fireEvent.click(screen.getByTestId('wizard-cancel'));

      expect(mockOnCancel).toHaveBeenCalled();
    });
  });

  describe('form submission', () => {
    it('calls onComplete with configuration on submit', () => {
      render(<RestConnectorWizard {...defaultProps} />);

      fireEvent.click(screen.getByTestId('wizard-submit'));

      expect(mockOnComplete).toHaveBeenCalled();
    });

    it('includes all configuration fields in submitted data', () => {
      const initialConfig: Partial<RestConnectorConfig> = {
        baseUrl: 'https://api.example.com',
        auth: { type: 'bearer', token: 'test-token' },
        timeoutSeconds: 30,
        verifySsl: true,
      };

      render(<RestConnectorWizard {...defaultProps} initialConfig={initialConfig} />);

      fireEvent.click(screen.getByTestId('wizard-submit'));

      expect(mockOnComplete).toHaveBeenCalledWith(
        expect.objectContaining({
          baseUrl: 'https://api.example.com',
          auth: expect.objectContaining({ type: 'bearer' }),
        })
      );
    });

    it('includes default config values', () => {
      render(<RestConnectorWizard {...defaultProps} />);

      fireEvent.click(screen.getByTestId('wizard-submit'));

      expect(mockOnComplete).toHaveBeenCalledWith(
        expect.objectContaining({
          baseUrl: '',
          auth: { type: 'none' },
          timeoutSeconds: 30,
          verifySsl: true,
          defaultHeaders: {},
          endpoints: [],
        })
      );
    });
  });
});

describe('RestAuthConfig types', () => {
  describe('auth type structures', () => {
    it('handles none auth type', () => {
      const auth: RestAuthConfig = { type: 'none' };
      expect(auth.type).toBe('none');
    });

    it('handles basic auth type', () => {
      const auth: RestAuthConfig = {
        type: 'basic',
        username: 'user',
        password: 'pass',
      };
      expect(auth.username).toBe('user');
      expect(auth.password).toBe('pass');
    });

    it('handles bearer auth type', () => {
      const auth: RestAuthConfig = {
        type: 'bearer',
        token: 'my-token',
      };
      expect(auth.token).toBe('my-token');
    });

    it('handles api_key auth type in header', () => {
      const auth: RestAuthConfig = {
        type: 'api_key',
        apiKey: 'my-api-key',
        apiKeyHeader: 'X-API-Key',
        apiKeyInQuery: false,
      };
      expect(auth.apiKey).toBe('my-api-key');
      expect(auth.apiKeyHeader).toBe('X-API-Key');
      expect(auth.apiKeyInQuery).toBe(false);
    });

    it('handles api_key auth type in query', () => {
      const auth: RestAuthConfig = {
        type: 'api_key',
        apiKey: 'my-api-key',
        apiKeyInQuery: true,
        apiKeyQueryParam: 'api_key',
      };
      expect(auth.apiKeyInQuery).toBe(true);
      expect(auth.apiKeyQueryParam).toBe('api_key');
    });

    it('handles api_key auth type with prefix', () => {
      const auth: RestAuthConfig = {
        type: 'api_key',
        apiKey: 'my-api-key',
        apiKeyHeader: 'Authorization',
        apiKeyPrefix: 'ApiKey ',
      };
      expect(auth.apiKeyPrefix).toBe('ApiKey ');
    });

    it('handles oauth2 auth type', () => {
      const auth: RestAuthConfig = {
        type: 'oauth2',
        clientId: 'client-id',
        clientSecret: 'client-secret',
        tokenUrl: 'https://auth.example.com/token',
        scope: 'read write',
      };
      expect(auth.clientId).toBe('client-id');
      expect(auth.clientSecret).toBe('client-secret');
      expect(auth.tokenUrl).toBe('https://auth.example.com/token');
      expect(auth.scope).toBe('read write');
    });
  });
});

describe('RestConnectorConfig types', () => {
  it('creates valid config object', () => {
    const config: RestConnectorConfig = {
      baseUrl: 'https://api.example.com',
      auth: { type: 'none' },
      timeoutSeconds: 30,
      verifySsl: true,
      defaultHeaders: {
        'Content-Type': 'application/json',
      },
      endpoints: [
        {
          name: 'users',
          path: '/users',
          method: 'GET',
          headers: {},
          queryParams: {},
          fieldMappings: [],
        },
      ],
    };

    expect(config.baseUrl).toBe('https://api.example.com');
    expect(config.timeoutSeconds).toBe(30);
    expect(config.verifySsl).toBe(true);
    expect(config.defaultHeaders['Content-Type']).toBe('application/json');
    expect(config.endpoints).toHaveLength(1);
    expect(config.endpoints[0].name).toBe('users');
  });

  it('handles endpoint with offset pagination', () => {
    const config: RestConnectorConfig = {
      baseUrl: 'https://api.example.com',
      auth: { type: 'none' },
      timeoutSeconds: 30,
      verifySsl: true,
      defaultHeaders: {},
      endpoints: [
        {
          name: 'users',
          path: '/users',
          method: 'GET',
          headers: {},
          queryParams: {},
          fieldMappings: [],
          pagination: {
            type: 'offset',
            offsetParam: 'offset',
            limitParam: 'limit',
            pageSize: 100,
            totalPath: 'meta.total',
          },
        },
      ],
    };

    expect(config.endpoints[0].pagination?.type).toBe('offset');
    expect(config.endpoints[0].pagination?.offsetParam).toBe('offset');
    expect(config.endpoints[0].pagination?.limitParam).toBe('limit');
    expect(config.endpoints[0].pagination?.pageSize).toBe(100);
    expect(config.endpoints[0].pagination?.totalPath).toBe('meta.total');
  });

  it('handles endpoint with page pagination', () => {
    const config: RestConnectorConfig = {
      baseUrl: 'https://api.example.com',
      auth: { type: 'none' },
      timeoutSeconds: 30,
      verifySsl: true,
      defaultHeaders: {},
      endpoints: [
        {
          name: 'users',
          path: '/users',
          method: 'GET',
          headers: {},
          queryParams: {},
          fieldMappings: [],
          pagination: {
            type: 'page',
            pageParam: 'page',
            perPageParam: 'per_page',
            pageSize: 50,
            totalPagesPath: 'meta.total_pages',
          },
        },
      ],
    };

    expect(config.endpoints[0].pagination?.type).toBe('page');
    expect(config.endpoints[0].pagination?.pageParam).toBe('page');
    expect(config.endpoints[0].pagination?.perPageParam).toBe('per_page');
  });

  it('handles endpoint with cursor pagination', () => {
    const config: RestConnectorConfig = {
      baseUrl: 'https://api.example.com',
      auth: { type: 'none' },
      timeoutSeconds: 30,
      verifySsl: true,
      defaultHeaders: {},
      endpoints: [
        {
          name: 'users',
          path: '/users',
          method: 'GET',
          headers: {},
          queryParams: {},
          fieldMappings: [],
          pagination: {
            type: 'cursor',
            cursorParam: 'cursor',
            nextCursorPath: 'meta.next_cursor',
          },
        },
      ],
    };

    expect(config.endpoints[0].pagination?.type).toBe('cursor');
    expect(config.endpoints[0].pagination?.cursorParam).toBe('cursor');
    expect(config.endpoints[0].pagination?.nextCursorPath).toBe('meta.next_cursor');
  });

  it('handles endpoint with link header pagination', () => {
    const config: RestConnectorConfig = {
      baseUrl: 'https://api.example.com',
      auth: { type: 'none' },
      timeoutSeconds: 30,
      verifySsl: true,
      defaultHeaders: {},
      endpoints: [
        {
          name: 'users',
          path: '/users',
          method: 'GET',
          headers: {},
          queryParams: {},
          fieldMappings: [],
          pagination: {
            type: 'link_header',
          },
        },
      ],
    };

    expect(config.endpoints[0].pagination?.type).toBe('link_header');
  });

  it('handles endpoint with field mappings', () => {
    const config: RestConnectorConfig = {
      baseUrl: 'https://api.example.com',
      auth: { type: 'none' },
      timeoutSeconds: 30,
      verifySsl: true,
      defaultHeaders: {},
      endpoints: [
        {
          name: 'users',
          path: '/users',
          method: 'GET',
          headers: {},
          queryParams: {},
          dataPath: 'data.users',
          fieldMappings: [
            { sourcePath: 'id', targetName: 'user_id', targetType: 'string' },
            { sourcePath: 'email', targetName: 'email', targetType: 'string' },
            { sourcePath: 'created_at', targetName: 'created_date', targetType: 'date' },
            { sourcePath: 'is_active', targetName: 'active', targetType: 'boolean' },
            { sourcePath: 'age', targetName: 'age', targetType: 'integer' },
            { sourcePath: 'balance', targetName: 'balance', targetType: 'number' },
          ],
        },
      ],
    };

    expect(config.endpoints[0].dataPath).toBe('data.users');
    expect(config.endpoints[0].fieldMappings).toHaveLength(6);
    expect(config.endpoints[0].fieldMappings[0]).toEqual({
      sourcePath: 'id',
      targetName: 'user_id',
      targetType: 'string',
    });
    expect(config.endpoints[0].fieldMappings[2].targetType).toBe('date');
  });

  it('handles endpoint with custom headers and query params', () => {
    const config: RestConnectorConfig = {
      baseUrl: 'https://api.example.com',
      auth: { type: 'none' },
      timeoutSeconds: 30,
      verifySsl: true,
      defaultHeaders: {},
      endpoints: [
        {
          name: 'users',
          path: '/users',
          method: 'GET',
          headers: {
            'X-Custom-Header': 'custom-value',
            Accept: 'application/json',
          },
          queryParams: {
            status: 'active',
            sort: 'created_at',
          },
          fieldMappings: [],
        },
      ],
    };

    expect(config.endpoints[0].headers['X-Custom-Header']).toBe('custom-value');
    expect(config.endpoints[0].queryParams.status).toBe('active');
  });

  it('handles POST endpoint with body', () => {
    const config: RestConnectorConfig = {
      baseUrl: 'https://api.example.com',
      auth: { type: 'none' },
      timeoutSeconds: 30,
      verifySsl: true,
      defaultHeaders: {},
      endpoints: [
        {
          name: 'search_users',
          path: '/users/search',
          method: 'POST',
          headers: {},
          queryParams: {},
          body: JSON.stringify({ filter: { active: true } }),
          fieldMappings: [],
        },
      ],
    };

    expect(config.endpoints[0].method).toBe('POST');
    expect(config.endpoints[0].body).toBe('{"filter":{"active":true}}');
  });

  it('handles multiple endpoints', () => {
    const config: RestConnectorConfig = {
      baseUrl: 'https://api.example.com',
      auth: { type: 'bearer', token: 'secret' },
      timeoutSeconds: 60,
      verifySsl: false,
      defaultHeaders: {
        'Content-Type': 'application/json',
      },
      endpoints: [
        {
          name: 'users',
          path: '/users',
          method: 'GET',
          headers: {},
          queryParams: {},
          fieldMappings: [],
        },
        {
          name: 'orders',
          path: '/orders',
          method: 'GET',
          headers: {},
          queryParams: {},
          fieldMappings: [],
        },
        {
          name: 'products',
          path: '/products',
          method: 'GET',
          headers: {},
          queryParams: {},
          fieldMappings: [],
        },
      ],
    };

    expect(config.endpoints).toHaveLength(3);
    expect(config.endpoints.map((e) => e.name)).toEqual(['users', 'orders', 'products']);
  });
});
