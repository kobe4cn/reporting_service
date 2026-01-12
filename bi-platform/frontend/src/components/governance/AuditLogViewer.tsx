/**
 * 审计日志查看器组件
 * TODO: 实现完整功能
 */

import { Container, Header, Box } from '@cloudscape-design/components';

export interface AuditLogViewerProps {
  filters?: {
    startDate?: string;
    endDate?: string;
    userId?: string;
    action?: string;
  };
  onError?: (message: string) => void;
}

export function AuditLogViewer({ filters }: AuditLogViewerProps) {
  return (
    <Container header={<Header variant="h2">审计日志</Header>}>
      <Box color="text-body-secondary">
        审计日志查看器功能开发中...
      </Box>
    </Container>
  );
}

export default AuditLogViewer;
