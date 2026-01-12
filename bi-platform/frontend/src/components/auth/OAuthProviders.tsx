/**
 * OAuth 提供商配置
 * 定义支持的第三方登录提供商及其样式配置
 */

import React from 'react';

// OAuth 提供商标识
export type OAuthProviderType = 'google' | 'github' | 'azure';

// OAuth 提供商配置接口
export interface OAuthProviderConfig {
  id: OAuthProviderType;
  name: string;
  icon: React.ReactNode;
  // 按钮样式配置
  styles: {
    backgroundColor: string;
    textColor: string;
    borderColor: string;
    hoverBackgroundColor: string;
  };
}

// Google 图标 SVG
const GoogleIcon: React.FC<{ size?: number }> = ({ size = 20 }) => (
  <svg width={size} height={size} viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg">
    <path
      fill="#EA4335"
      d="M5.26 9.76A7.44 7.44 0 0 1 12 4.5c1.78 0 3.42.64 4.7 1.69l3.52-3.52A12.02 12.02 0 0 0 12 0C7.39 0 3.4 2.7 1.39 6.65l3.87 3.11z"
    />
    <path
      fill="#34A853"
      d="M16.04 18.01A7.36 7.36 0 0 1 12 19.5a7.44 7.44 0 0 1-6.74-5.26l-3.87 3.11A11.95 11.95 0 0 0 12 24c3.04 0 5.82-1.13 7.93-3l-3.89-2.99z"
    />
    <path
      fill="#4A90E2"
      d="M19.93 21c2.51-2.34 4.07-5.81 4.07-9.75 0-.82-.09-1.64-.26-2.42H12v4.64h6.68a5.86 5.86 0 0 1-2.64 3.54l3.89 2.99z"
    />
    <path
      fill="#FBBC05"
      d="M5.26 14.24A7.46 7.46 0 0 1 4.5 12c0-.79.13-1.55.36-2.26L.99 6.63A11.93 11.93 0 0 0 0 12c0 1.92.46 3.74 1.27 5.35l3.99-3.11z"
    />
  </svg>
);

// GitHub 图标 SVG
const GitHubIcon: React.FC<{ size?: number; color?: string }> = ({ size = 20, color = '#ffffff' }) => (
  <svg width={size} height={size} viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg">
    <path
      fill={color}
      d="M12 0C5.37 0 0 5.37 0 12c0 5.31 3.435 9.795 8.205 11.385.6.105.825-.255.825-.57 0-.285-.015-1.23-.015-2.235-3.015.555-3.795-.735-4.035-1.41-.135-.345-.72-1.41-1.23-1.695-.42-.225-1.02-.78-.015-.795.945-.015 1.62.87 1.845 1.23 1.08 1.815 2.805 1.305 3.495.99.105-.78.42-1.305.765-1.605-2.67-.3-5.46-1.335-5.46-5.925 0-1.305.465-2.385 1.23-3.225-.12-.3-.54-1.53.12-3.18 0 0 1.005-.315 3.3 1.23.96-.27 1.98-.405 3-.405s2.04.135 3 .405c2.295-1.56 3.3-1.23 3.3-1.23.66 1.65.24 2.88.12 3.18.765.84 1.23 1.905 1.23 3.225 0 4.605-2.805 5.625-5.475 5.925.435.375.81 1.095.81 2.22 0 1.605-.015 2.895-.015 3.3 0 .315.225.69.825.57A12.02 12.02 0 0 0 24 12c0-6.63-5.37-12-12-12z"
    />
  </svg>
);

// Azure AD 图标 SVG
const AzureIcon: React.FC<{ size?: number; color?: string }> = ({ size = 20, color = '#ffffff' }) => (
  <svg width={size} height={size} viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg">
    <path
      fill={color}
      d="M5.483 21.3H24L14.025 4.013l-3.038 8.347 5.836 6.938L5.483 21.3zM13.23 2.7L6.105 8.677 0 19.253h5.505l7.725-16.553z"
    />
  </svg>
);

// OAuth 提供商配置列表
export const oauthProviders: OAuthProviderConfig[] = [
  {
    id: 'google',
    name: 'Google',
    icon: <GoogleIcon />,
    styles: {
      backgroundColor: '#ffffff',
      textColor: '#3c4043',
      borderColor: '#dadce0',
      hoverBackgroundColor: '#f7f8f8',
    },
  },
  {
    id: 'github',
    name: 'GitHub',
    icon: <GitHubIcon />,
    styles: {
      backgroundColor: '#24292e',
      textColor: '#ffffff',
      borderColor: '#24292e',
      hoverBackgroundColor: '#2f363d',
    },
  },
  {
    id: 'azure',
    name: 'Azure AD',
    icon: <AzureIcon />,
    styles: {
      backgroundColor: '#0078d4',
      textColor: '#ffffff',
      borderColor: '#0078d4',
      hoverBackgroundColor: '#106ebe',
    },
  },
];

// 根据 ID 获取提供商配置
export const getProviderConfig = (providerId: OAuthProviderType): OAuthProviderConfig | undefined => {
  return oauthProviders.find((provider) => provider.id === providerId);
};

// 获取 OAuth 授权 URL（供后续实现使用）
export const getOAuthAuthorizeUrl = (providerId: OAuthProviderType): string => {
  const baseUrl = import.meta.env.VITE_API_BASE_URL || '/api/v1';
  return `${baseUrl}/auth/oauth/${providerId}/authorize`;
};
