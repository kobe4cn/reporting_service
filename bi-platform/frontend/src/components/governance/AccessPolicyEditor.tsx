/**
 * 访问策略编辑器组件
 * TODO: 实现完整功能
 */

import { Container, Header, Box } from '@cloudscape-design/components';

export interface AccessPolicyEditorProps {
  policyId?: string;
  onSave?: (policy: unknown) => void;
  onCancel?: () => void;
  onSuccess?: (message: string) => void;
  onError?: (message: string) => void;
}

export function AccessPolicyEditor({ policyId, onSave, onCancel }: AccessPolicyEditorProps) {
  return (
    <Container header={<Header variant="h2">访问策略编辑</Header>}>
      <Box color="text-body-secondary">
        访问策略编辑器功能开发中...
      </Box>
    </Container>
  );
}

export default AccessPolicyEditor;
