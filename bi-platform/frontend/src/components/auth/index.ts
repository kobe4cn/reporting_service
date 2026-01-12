/**
 * Auth 组件统一导出
 */

export { OAuthButton, OAuthButtonGroup } from './OAuthButton';
export type { OAuthButtonProps, OAuthButtonGroupProps } from './OAuthButton';

export { oauthProviders, getProviderConfig, getOAuthAuthorizeUrl } from './OAuthProviders';
export type { OAuthProviderType, OAuthProviderConfig } from './OAuthProviders';
