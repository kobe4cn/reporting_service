/**
 * 分享链接生成组件
 * 用于创建和管理公开分享链接
 */

import { useState, useCallback } from 'react';
import {
  SpaceBetween,
  Box,
  Button,
  Input,
  FormField,
  Toggle,
  DatePicker,
  Alert,
  ExpandableSection,
  CopyToClipboard,
  ColumnLayout,
  Container,
  Header,
  Spinner,
  StatusIndicator,
} from '@cloudscape-design/components';
import type {
  ShareLink as ShareLinkType,
  SharePermissionLevel,
  ShareableResourceType,
  CreateShareLinkRequest,
} from '@/services/collaboration.service';
import SharePermissions from './SharePermissions';

export interface ShareLinkProps {
  /** 资源类型 */
  resourceType: ShareableResourceType;
  /** 资源 ID */
  resourceId: string;
  /** 现有的分享链接 */
  existingLink?: ShareLinkType;
  /** 创建链接回调 */
  onCreateLink: (data: Omit<CreateShareLinkRequest, 'resourceType' | 'resourceId'>) => Promise<ShareLinkType>;
  /** 更新链接回调 */
  onUpdateLink?: (linkId: string, data: Partial<CreateShareLinkRequest>) => Promise<ShareLinkType>;
  /** 禁用链接回调 */
  onDisableLink?: (linkId: string) => Promise<void>;
  /** 是否正在加载 */
  loading?: boolean;
}

/**
 * 分享链接管理组件
 */
export default function ShareLink({
  resourceType: _resourceType,
  resourceId: _resourceId,
  existingLink,
  onCreateLink,
  onUpdateLink: _onUpdateLink,
  onDisableLink,
  loading = false,
}: ShareLinkProps) {
  const [link, setLink] = useState<ShareLinkType | undefined>(existingLink);
  const [isCreating, setIsCreating] = useState(false);
  const [isUpdating, setIsUpdating] = useState(false);
  const [error, setError] = useState<string | null>(null);

  // 创建链接时的表单状态
  const [permission, setPermission] = useState<SharePermissionLevel>('view');
  const [hasPassword, setHasPassword] = useState(false);
  const [password, setPassword] = useState('');
  const [hasExpiry, setHasExpiry] = useState(false);
  const [expiryDate, setExpiryDate] = useState('');
  const [hasMaxViews, setHasMaxViews] = useState(false);
  const [maxViews, setMaxViews] = useState<number>(100);
  const [allowDownload, setAllowDownload] = useState(true);

  // 创建分享链接
  const handleCreateLink = useCallback(async () => {
    setIsCreating(true);
    setError(null);

    try {
      const newLink = await onCreateLink({
        permission,
        password: hasPassword ? password : undefined,
        expiresAt: hasExpiry && expiryDate ? new Date(expiryDate).toISOString() : undefined,
        maxViews: hasMaxViews ? maxViews : undefined,
        allowDownload,
      });
      setLink(newLink);
    } catch (err) {
      setError(err instanceof Error ? err.message : '创建链接失败');
    } finally {
      setIsCreating(false);
    }
  }, [permission, hasPassword, password, hasExpiry, expiryDate, hasMaxViews, maxViews, allowDownload, onCreateLink]);

  // 禁用分享链接
  const handleDisableLink = useCallback(async () => {
    if (!link || !onDisableLink) return;

    setIsUpdating(true);
    setError(null);

    try {
      await onDisableLink(link.id);
      setLink(undefined);
    } catch (err) {
      setError(err instanceof Error ? err.message : '禁用链接失败');
    } finally {
      setIsUpdating(false);
    }
  }, [link, onDisableLink]);

  // 生成随机密码
  const generatePassword = useCallback(() => {
    const chars = 'ABCDEFGHJKLMNPQRSTUVWXYZabcdefghjkmnpqrstuvwxyz23456789';
    let result = '';
    for (let i = 0; i < 8; i++) {
      result += chars.charAt(Math.floor(Math.random() * chars.length));
    }
    setPassword(result);
  }, []);

  if (loading) {
    return (
      <Box textAlign="center" padding="l">
        <Spinner size="large" />
        <Box margin={{ top: 's' }}>加载中...</Box>
      </Box>
    );
  }

  // 如果已有链接，显示链接信息
  if (link?.isActive) {
    return (
      <Container
        header={
          <Header
            variant="h3"
            description="任何拥有此链接的人都可以访问"
            actions={
              <Button
                onClick={handleDisableLink}
                loading={isUpdating}
                variant="normal"
              >
                禁用链接
              </Button>
            }
          >
            公开链接
          </Header>
        }
      >
        <SpaceBetween size="m">
          {error && (
            <Alert type="error" dismissible onDismiss={() => setError(null)}>
              {error}
            </Alert>
          )}

          <FormField label="分享链接">
            <SpaceBetween direction="horizontal" size="xs">
              <div style={{ flex: 1 }}>
                <Input value={link.url} readOnly />
              </div>
              <CopyToClipboard
                copyButtonAriaLabel="复制链接"
                copySuccessText="已复制!"
                copyErrorText="复制失败"
                textToCopy={link.url}
                variant="button"
              />
            </SpaceBetween>
          </FormField>

          <ColumnLayout columns={2} variant="text-grid">
            <div>
              <Box variant="awsui-key-label">权限</Box>
              <Box>{link.permission === 'view' ? '查看' : link.permission === 'edit' ? '编辑' : '管理'}</Box>
            </div>
            <div>
              <Box variant="awsui-key-label">密码保护</Box>
              <Box>{link.requiresPassword ? '已启用' : '未启用'}</Box>
            </div>
            <div>
              <Box variant="awsui-key-label">过期时间</Box>
              <Box>
                {link.expiresAt
                  ? new Date(link.expiresAt).toLocaleDateString('zh-CN')
                  : '永不过期'}
              </Box>
            </div>
            <div>
              <Box variant="awsui-key-label">访问次数</Box>
              <Box>
                {link.currentViews}
                {link.maxViews ? ` / ${link.maxViews}` : ''}
              </Box>
            </div>
            <div>
              <Box variant="awsui-key-label">允许下载</Box>
              <Box>{link.allowDownload ? '是' : '否'}</Box>
            </div>
            <div>
              <Box variant="awsui-key-label">创建时间</Box>
              <Box>{new Date(link.createdAt).toLocaleDateString('zh-CN')}</Box>
            </div>
          </ColumnLayout>

          {link.requiresPassword && link.password && (
            <Alert type="info">
              密码: <strong>{link.password}</strong>
              <Box variant="small" color="text-body-secondary">
                请妥善保管密码，分享链接时一并告知接收者
              </Box>
            </Alert>
          )}
        </SpaceBetween>
      </Container>
    );
  }

  // 创建新链接的表单
  return (
    <Container
      header={
        <Header variant="h3" description="创建一个任何人都可以访问的公开链接">
          创建公开链接
        </Header>
      }
    >
      <SpaceBetween size="m">
        {error && (
          <Alert type="error" dismissible onDismiss={() => setError(null)}>
            {error}
          </Alert>
        )}

        <FormField label="访问权限" description="链接持有者的权限级别">
          <SharePermissions
            value={permission}
            onChange={setPermission}
            availablePermissions={['view', 'edit']}
            showDescription
          />
        </FormField>

        <ExpandableSection headerText="高级设置" variant="footer">
          <SpaceBetween size="m">
            <FormField>
              <Toggle
                checked={hasPassword}
                onChange={({ detail }) => setHasPassword(detail.checked)}
              >
                启用密码保护
              </Toggle>
            </FormField>

            {hasPassword && (
              <FormField label="密码">
                <SpaceBetween direction="horizontal" size="xs">
                  <Input
                    value={password}
                    onChange={({ detail }) => setPassword(detail.value)}
                    placeholder="输入密码"
                  />
                  <Button onClick={generatePassword} iconName="refresh">
                    随机生成
                  </Button>
                </SpaceBetween>
              </FormField>
            )}

            <FormField>
              <Toggle
                checked={hasExpiry}
                onChange={({ detail }) => setHasExpiry(detail.checked)}
              >
                设置过期时间
              </Toggle>
            </FormField>

            {hasExpiry && (
              <FormField label="过期日期">
                <DatePicker
                  value={expiryDate}
                  onChange={({ detail }) => setExpiryDate(detail.value)}
                  placeholder="选择日期"
                  isDateEnabled={(date) => date.getTime() > Date.now()}
                />
              </FormField>
            )}

            <FormField>
              <Toggle
                checked={hasMaxViews}
                onChange={({ detail }) => setHasMaxViews(detail.checked)}
              >
                限制访问次数
              </Toggle>
            </FormField>

            {hasMaxViews && (
              <FormField label="最大访问次数">
                <Input
                  type="number"
                  value={String(maxViews)}
                  onChange={({ detail }) => setMaxViews(parseInt(detail.value) || 100)}
                />
              </FormField>
            )}

            <FormField>
              <Toggle
                checked={allowDownload}
                onChange={({ detail }) => setAllowDownload(detail.checked)}
              >
                允许下载
              </Toggle>
            </FormField>
          </SpaceBetween>
        </ExpandableSection>

        <Box float="right">
          <Button
            variant="primary"
            onClick={handleCreateLink}
            loading={isCreating}
            iconName="external"
          >
            创建链接
          </Button>
        </Box>
      </SpaceBetween>
    </Container>
  );
}

// 简化版链接显示组件
export interface ShareLinkDisplayProps {
  link: ShareLinkType;
  onDisable?: () => void;
  compact?: boolean;
}

export function ShareLinkDisplay({ link, onDisable, compact = false }: ShareLinkDisplayProps) {
  if (!link.isActive) {
    return (
      <StatusIndicator type="stopped">链接已禁用</StatusIndicator>
    );
  }

  if (compact) {
    return (
      <SpaceBetween direction="horizontal" size="xs">
        <StatusIndicator type="success">已启用</StatusIndicator>
        <CopyToClipboard
          copyButtonAriaLabel="复制链接"
          copySuccessText="已复制!"
          copyErrorText="复制失败"
          textToCopy={link.url}
          variant="icon"
        />
      </SpaceBetween>
    );
  }

  return (
    <SpaceBetween size="xs">
      <SpaceBetween direction="horizontal" size="xs">
        <Input value={link.url} readOnly />
        <CopyToClipboard
          copyButtonAriaLabel="复制链接"
          copySuccessText="已复制!"
          copyErrorText="复制失败"
          textToCopy={link.url}
          variant="button"
        />
        {onDisable && (
          <Button onClick={onDisable} iconName="close" variant="icon" />
        )}
      </SpaceBetween>
      <Box variant="small" color="text-body-secondary">
        {link.requiresPassword && '需要密码 | '}
        {link.expiresAt
          ? `${new Date(link.expiresAt).toLocaleDateString('zh-CN')} 过期`
          : '永不过期'}
        {link.maxViews && ` | ${link.currentViews}/${link.maxViews} 次访问`}
      </Box>
    </SpaceBetween>
  );
}
