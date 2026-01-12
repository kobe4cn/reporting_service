/**
 * OAuth 登录按钮组件
 * 提供统一的第三方登录按钮样式和交互
 */

import React, { useState } from 'react';
import { Spinner } from '@cloudscape-design/components';
import type { OAuthProviderType, OAuthProviderConfig } from './OAuthProviders';
import { getProviderConfig } from './OAuthProviders';

export interface OAuthButtonProps {
  /** OAuth 提供商类型 */
  provider: OAuthProviderType;
  /** 自定义配置（覆盖默认配置） */
  customConfig?: Partial<OAuthProviderConfig>;
  /** 点击回调 */
  onClick?: (provider: OAuthProviderType) => void | Promise<void>;
  /** 是否禁用 */
  disabled?: boolean;
  /** 是否显示加载状态 */
  loading?: boolean;
  /** 按钮宽度是否填满容器 */
  fullWidth?: boolean;
  /** 自定义类名 */
  className?: string;
}

/**
 * OAuth 登录按钮
 * 根据提供商自动应用对应的图标和样式
 */
export const OAuthButton: React.FC<OAuthButtonProps> = ({
  provider,
  customConfig,
  onClick,
  disabled = false,
  loading: externalLoading,
  fullWidth = true,
  className,
}) => {
  const [internalLoading, setInternalLoading] = useState(false);

  // 合并默认配置和自定义配置
  const defaultConfig = getProviderConfig(provider);
  if (!defaultConfig) {
    console.error(`Unknown OAuth provider: ${provider}`);
    return null;
  }

  const config: OAuthProviderConfig = {
    ...defaultConfig,
    ...customConfig,
    styles: {
      ...defaultConfig.styles,
      ...customConfig?.styles,
    },
  };

  const isLoading = externalLoading ?? internalLoading;

  const handleClick = async () => {
    if (disabled || isLoading) return;

    if (onClick) {
      try {
        setInternalLoading(true);
        await onClick(provider);
      } finally {
        setInternalLoading(false);
      }
    }
  };

  const buttonStyles: React.CSSProperties = {
    width: fullWidth ? '100%' : 'auto',
    backgroundColor: config.styles.backgroundColor,
    color: config.styles.textColor,
    border: `1px solid ${config.styles.borderColor}`,
    borderRadius: '4px',
    padding: '10px 16px',
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    gap: '12px',
    cursor: disabled || isLoading ? 'not-allowed' : 'pointer',
    opacity: disabled ? 0.6 : 1,
    transition: 'background-color 0.2s ease',
    fontWeight: 500,
    fontSize: '14px',
  };

  return (
    <button
      type="button"
      onClick={handleClick}
      disabled={disabled || isLoading}
      className={className}
      style={buttonStyles}
      onMouseEnter={(e) => {
        if (!disabled && !isLoading) {
          e.currentTarget.style.backgroundColor = config.styles.hoverBackgroundColor;
        }
      }}
      onMouseLeave={(e) => {
        e.currentTarget.style.backgroundColor = config.styles.backgroundColor;
      }}
    >
      {isLoading ? (
        <Spinner size="normal" />
      ) : (
        <>
          <span style={{ display: 'flex', alignItems: 'center' }}>
            {config.icon}
          </span>
          <span>Continue with {config.name}</span>
        </>
      )}
    </button>
  );
};

export interface OAuthButtonGroupProps {
  /** 要显示的提供商列表 */
  providers: OAuthProviderType[];
  /** 点击回调 */
  onProviderClick?: (provider: OAuthProviderType) => void | Promise<void>;
  /** 是否禁用所有按钮 */
  disabled?: boolean;
  /** 当前正在加载的提供商 */
  loadingProvider?: OAuthProviderType | null;
  /** 按钮之间的间距 */
  gap?: number;
}

/**
 * OAuth 按钮组
 * 便捷地显示多个 OAuth 登录按钮
 */
export const OAuthButtonGroup: React.FC<OAuthButtonGroupProps> = ({
  providers,
  onProviderClick,
  disabled = false,
  loadingProvider = null,
  gap = 12,
}) => {
  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: `${gap}px` }}>
      {providers.map((provider) => (
        <OAuthButton
          key={provider}
          provider={provider}
          onClick={onProviderClick}
          disabled={disabled || (loadingProvider !== null && loadingProvider !== provider)}
          loading={loadingProvider === provider}
        />
      ))}
    </div>
  );
};

export default OAuthButton;
