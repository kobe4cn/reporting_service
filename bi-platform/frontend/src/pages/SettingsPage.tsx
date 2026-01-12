import { useState } from 'react';
import {
  Box,
  Button,
  Container,
  Header,
  SpaceBetween,
  Tabs,
  FormField,
  Input,
  Select,
  Toggle,
  ColumnLayout,
  Alert,
} from '@cloudscape-design/components';
import { useAuthStore } from '@stores/authStore';

function ProfileSettings() {
  const { user } = useAuthStore();

  return (
    <Container header={<Header variant="h2">Profile Settings</Header>}>
      <SpaceBetween size="l">
        <ColumnLayout columns={2}>
          <FormField label="Name">
            <Input value={user?.name || ''} />
          </FormField>
          <FormField label="Email">
            <Input value={user?.email || ''} disabled />
          </FormField>
        </ColumnLayout>

        <FormField label="Role">
          <Input value={user?.role || ''} disabled />
        </FormField>

        <Box float="right">
          <Button variant="primary">Save Changes</Button>
        </Box>
      </SpaceBetween>
    </Container>
  );
}

function PreferencesSettings() {
  const [theme, setTheme] = useState<{ value: string; label: string }>({
    value: 'light',
    label: 'Light',
  });
  const [emailNotifications, setEmailNotifications] = useState(true);
  const [slackNotifications, setSlackNotifications] = useState(false);

  return (
    <Container header={<Header variant="h2">Preferences</Header>}>
      <SpaceBetween size="l">
        <FormField label="Theme">
          <Select
            selectedOption={theme}
            onChange={({ detail }) =>
              setTheme(detail.selectedOption as { value: string; label: string })
            }
            options={[
              { value: 'light', label: 'Light' },
              { value: 'dark', label: 'Dark' },
              { value: 'system', label: 'System' },
            ]}
          />
        </FormField>

        <FormField label="Language">
          <Select
            selectedOption={{ value: 'en', label: 'English' }}
            options={[
              { value: 'en', label: 'English' },
              { value: 'zh', label: '中文' },
              { value: 'ja', label: '日本語' },
            ]}
          />
        </FormField>

        <FormField label="Timezone">
          <Select
            selectedOption={{ value: 'utc', label: 'UTC' }}
            options={[
              { value: 'utc', label: 'UTC' },
              { value: 'pst', label: 'Pacific Time (PT)' },
              { value: 'est', label: 'Eastern Time (ET)' },
              { value: 'cst', label: 'China Standard Time (CST)' },
            ]}
          />
        </FormField>

        <Header variant="h3">Notifications</Header>

        <Toggle
          checked={emailNotifications}
          onChange={({ detail }) => setEmailNotifications(detail.checked)}
        >
          Email notifications
        </Toggle>

        <Toggle
          checked={slackNotifications}
          onChange={({ detail }) => setSlackNotifications(detail.checked)}
        >
          Slack notifications
        </Toggle>

        <Box float="right">
          <Button variant="primary">Save Preferences</Button>
        </Box>
      </SpaceBetween>
    </Container>
  );
}

function SecuritySettings() {
  const [currentPassword, setCurrentPassword] = useState('');
  const [newPassword, setNewPassword] = useState('');
  const [confirmPassword, setConfirmPassword] = useState('');

  return (
    <Container header={<Header variant="h2">Security</Header>}>
      <SpaceBetween size="l">
        <Header variant="h3">Change Password</Header>

        <FormField label="Current Password">
          <Input type="password" value={currentPassword} onChange={({ detail }) => setCurrentPassword(detail.value)} />
        </FormField>

        <FormField label="New Password">
          <Input type="password" value={newPassword} onChange={({ detail }) => setNewPassword(detail.value)} />
        </FormField>

        <FormField label="Confirm New Password">
          <Input type="password" value={confirmPassword} onChange={({ detail }) => setConfirmPassword(detail.value)} />
        </FormField>

        <Button>Change Password</Button>

        <Header variant="h3">Two-Factor Authentication</Header>

        <Alert type="info">
          Two-factor authentication adds an extra layer of security to your account.
        </Alert>

        <Button>Enable 2FA</Button>

        <Header variant="h3">Active Sessions</Header>

        <Box color="text-body-secondary">
          You are currently logged in from 1 device.
        </Box>

        <Button>Sign out all other sessions</Button>
      </SpaceBetween>
    </Container>
  );
}

function TenantSettings() {
  const { user } = useAuthStore();
  const [orgName, setOrgName] = useState('Acme Corporation');
  const [logoUrl, setLogoUrl] = useState('');
  const [primaryColor, setPrimaryColor] = useState('');

  return (
    <Container header={<Header variant="h2">Organization Settings</Header>}>
      <SpaceBetween size="l">
        <Alert type="info">
          Only organization administrators can modify these settings.
        </Alert>

        <FormField label="Organization Name">
          <Input value={orgName} onChange={({ detail }) => setOrgName(detail.value)} />
        </FormField>

        <FormField label="Tenant ID">
          <Input value={user?.tenantId || ''} disabled />
        </FormField>

        <Header variant="h3">Branding</Header>

        <FormField label="Logo URL">
          <Input value={logoUrl} placeholder="https://example.com/logo.png" onChange={({ detail }) => setLogoUrl(detail.value)} />
        </FormField>

        <FormField label="Primary Color">
          <Input value={primaryColor} placeholder="#0073bb" onChange={({ detail }) => setPrimaryColor(detail.value)} />
        </FormField>

        <Box float="right">
          <Button variant="primary">Save Organization Settings</Button>
        </Box>
      </SpaceBetween>
    </Container>
  );
}

export default function SettingsPage() {
  return (
    <SpaceBetween size="l">
      <Header variant="h1">Settings</Header>

      <Tabs
        tabs={[
          {
            id: 'profile',
            label: 'Profile',
            content: <ProfileSettings />,
          },
          {
            id: 'preferences',
            label: 'Preferences',
            content: <PreferencesSettings />,
          },
          {
            id: 'security',
            label: 'Security',
            content: <SecuritySettings />,
          },
          {
            id: 'organization',
            label: 'Organization',
            content: <TenantSettings />,
          },
        ]}
      />
    </SpaceBetween>
  );
}
