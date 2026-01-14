/**
 * Auth 组件统一导出
 */

export { OAuthButton, OAuthButtonGroup } from './OAuthButton';
export type { OAuthButtonProps, OAuthButtonGroupProps } from './OAuthButton';

export { oauthProviders, getProviderConfig, getOAuthAuthorizeUrl } from './OAuthProviders';
export type { OAuthProviderType, OAuthProviderConfig } from './OAuthProviders';

export {
  RouteGuard,
  usePermission,
  withPermission,
  Can,
  ROUTE_PERMISSIONS,
} from './RouteGuard';
export type {
  RoutePermission,
  RouteGuardProps,
  CanProps,
} from './RouteGuard';
