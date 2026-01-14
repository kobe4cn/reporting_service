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
import { useNavigate } from 'react-router-dom';
import { useTranslation } from 'react-i18next';
import { useAuthStore } from '@stores/authStore';

function ProfileSettings() {
  const { user, updateProfile } = useAuthStore();
  const { t } = useTranslation();
  const [name, setName] = useState(user?.name || '');
  const [saving, setSaving] = useState(false);
  const [saveSuccess, setSaveSuccess] = useState(false);
  const [saveError, setSaveError] = useState<string | null>(null);

  const handleSave = async () => {
    setSaving(true);
    setSaveSuccess(false);
    setSaveError(null);

    try {
      await updateProfile({ name });
      setSaveSuccess(true);
      setTimeout(() => setSaveSuccess(false), 3000);
    } catch (err) {
      setSaveError(err instanceof Error ? err.message : t('settings.saveFailed'));
    } finally {
      setSaving(false);
    }
  };

  return (
    <Container header={<Header variant="h2">{t('settings.profileSettings')}</Header>}>
      <SpaceBetween size="l">
        {saveSuccess && (
          <Alert type="success" dismissible onDismiss={() => setSaveSuccess(false)}>
            {t('settings.profileSaved')}
          </Alert>
        )}
        {saveError && (
          <Alert type="error" dismissible onDismiss={() => setSaveError(null)}>
            {saveError}
          </Alert>
        )}

        <ColumnLayout columns={2}>
          <FormField label={t('settings.name')}>
            <Input value={name} onChange={({ detail }) => setName(detail.value)} />
          </FormField>
          <FormField label={t('settings.email')}>
            <Input value={user?.email || ''} disabled />
          </FormField>
        </ColumnLayout>

        <FormField label={t('settings.role')}>
          <Input value={user?.role || ''} disabled />
        </FormField>

        <Box float="right">
          <Button variant="primary" loading={saving} onClick={handleSave}>
            {t('settings.saveChanges')}
          </Button>
        </Box>
      </SpaceBetween>
    </Container>
  );
}

function PreferencesSettings() {
  const { user, updatePreferences } = useAuthStore();
  const { t } = useTranslation();
  const [saving, setSaving] = useState(false);
  const [saveSuccess, setSaveSuccess] = useState(false);
  const [saveError, setSaveError] = useState<string | null>(null);

  const themeOptions = [
    { value: 'light', label: t('settings.themeLight') },
    { value: 'dark', label: t('settings.themeDark') },
    { value: 'system', label: t('settings.themeSystem') },
  ];

  const languageOptions = [
    { value: 'en', label: 'English' },
    { value: 'zh-CN', label: '简体中文' },
  ];

  const timezoneOptions = [
    { value: 'UTC', label: 'UTC' },
    { value: 'America/Los_Angeles', label: 'Pacific Time (PT)' },
    { value: 'America/New_York', label: 'Eastern Time (ET)' },
    { value: 'Asia/Shanghai', label: 'China Standard Time (CST)' },
    { value: 'Asia/Tokyo', label: 'Japan Standard Time (JST)' },
    { value: 'Europe/London', label: 'British Time (GMT/BST)' },
  ];

  const currentTheme = user?.preferences?.theme || 'light';
  const currentLanguage = user?.preferences?.language || 'en';
  const currentTimezone = user?.preferences?.timezone || 'UTC';

  const [theme, setTheme] = useState(
    themeOptions.find((o) => o.value === currentTheme) || themeOptions[0]
  );
  const [language, setLanguage] = useState(
    languageOptions.find((o) => o.value === currentLanguage) || languageOptions[0]
  );
  const [timezone, setTimezone] = useState(
    timezoneOptions.find((o) => o.value === currentTimezone) || timezoneOptions[0]
  );

  const [emailNotifications, setEmailNotifications] = useState(true);
  const [slackNotifications, setSlackNotifications] = useState(false);

  const handleSave = async () => {
    setSaving(true);
    setSaveSuccess(false);
    setSaveError(null);

    try {
      await updatePreferences({
        theme: theme.value as 'light' | 'dark' | 'system',
        language: language.value,
        timezone: timezone.value,
      });
      setSaveSuccess(true);
      setTimeout(() => setSaveSuccess(false), 3000);
    } catch (err) {
      setSaveError(err instanceof Error ? err.message : t('settings.saveFailed'));
    } finally {
      setSaving(false);
    }
  };

  return (
    <Container header={<Header variant="h2">{t('settings.preferencesSettings')}</Header>}>
      <SpaceBetween size="l">
        {saveSuccess && (
          <Alert type="success" dismissible onDismiss={() => setSaveSuccess(false)}>
            {t('settings.preferencesSaved')}
          </Alert>
        )}
        {saveError && (
          <Alert type="error" dismissible onDismiss={() => setSaveError(null)}>
            {saveError}
          </Alert>
        )}

        <FormField label={t('settings.theme')}>
          <Select
            selectedOption={theme}
            onChange={({ detail }) =>
              setTheme(detail.selectedOption as { value: string; label: string })
            }
            options={themeOptions}
          />
        </FormField>

        <FormField label={t('settings.language')}>
          <Select
            selectedOption={language}
            onChange={({ detail }) =>
              setLanguage(detail.selectedOption as { value: string; label: string })
            }
            options={languageOptions}
          />
        </FormField>

        <FormField label={t('settings.timezone')}>
          <Select
            selectedOption={timezone}
            onChange={({ detail }) =>
              setTimezone(detail.selectedOption as { value: string; label: string })
            }
            options={timezoneOptions}
          />
        </FormField>

        <Header variant="h3">{t('settings.notifications')}</Header>

        <Toggle
          checked={emailNotifications}
          onChange={({ detail }) => setEmailNotifications(detail.checked)}
        >
          {t('settings.emailNotifications')}
        </Toggle>

        <Toggle
          checked={slackNotifications}
          onChange={({ detail }) => setSlackNotifications(detail.checked)}
        >
          {t('settings.slackNotifications')}
        </Toggle>

        <Box float="right">
          <Button variant="primary" loading={saving} onClick={handleSave}>
            {t('settings.savePreferences')}
          </Button>
        </Box>
      </SpaceBetween>
    </Container>
  );
}

function SecuritySettings() {
  const { t } = useTranslation();
  const [currentPassword, setCurrentPassword] = useState('');
  const [newPassword, setNewPassword] = useState('');
  const [confirmPassword, setConfirmPassword] = useState('');

  return (
    <Container header={<Header variant="h2">{t('settings.securitySettings')}</Header>}>
      <SpaceBetween size="l">
        <Header variant="h3">{t('settings.changePassword')}</Header>

        <FormField label={t('settings.currentPassword')}>
          <Input type="password" value={currentPassword} onChange={({ detail }) => setCurrentPassword(detail.value)} />
        </FormField>

        <FormField label={t('settings.newPassword')}>
          <Input type="password" value={newPassword} onChange={({ detail }) => setNewPassword(detail.value)} />
        </FormField>

        <FormField label={t('settings.confirmPassword')}>
          <Input type="password" value={confirmPassword} onChange={({ detail }) => setConfirmPassword(detail.value)} />
        </FormField>

        <Button>{t('settings.changePassword')}</Button>

        <Header variant="h3">{t('settings.twoFactorAuth')}</Header>

        <Alert type="info">
          {t('settings.twoFactorInfo')}
        </Alert>

        <Button>{t('settings.enable2FA')}</Button>

        <Header variant="h3">{t('settings.activeSessions')}</Header>

        <Box color="text-body-secondary">
          {t('settings.sessionInfo')}
        </Box>

        <Button>{t('settings.signOutAll')}</Button>
      </SpaceBetween>
    </Container>
  );
}

function PermissionSettings() {
  const navigate = useNavigate();
  const { user } = useAuthStore();
  const { t } = useTranslation();
  const isAdmin = user?.role === 'admin' || user?.role === 'owner';

  if (!isAdmin) {
    return (
      <Container header={<Header variant="h2">{t('settings.permissionManagement')}</Header>}>
        <Alert type="warning">
          {t('settings.adminOnly')}
        </Alert>
      </Container>
    );
  }

  return (
    <Container header={<Header variant="h2">{t('settings.permissionManagement')}</Header>}>
      <SpaceBetween size="l">
        <Alert type="info">
          {t('settings.permissionInfo')}
        </Alert>

        <ColumnLayout columns={2}>
          <Container
            header={<Header variant="h3">{t('settings.roleManagement')}</Header>}
          >
            <SpaceBetween size="m">
              <Box>{t('settings.roleManagementDesc')}</Box>
              <Button onClick={() => navigate('/settings/roles')}>
                {t('settings.manageRoles')}
              </Button>
            </SpaceBetween>
          </Container>

          <Container
            header={<Header variant="h3">{t('settings.userPermissions')}</Header>}
          >
            <SpaceBetween size="m">
              <Box>{t('settings.userPermissionsDesc')}</Box>
              <Button onClick={() => navigate('/settings/permissions')}>
                {t('settings.managePermissions')}
              </Button>
            </SpaceBetween>
          </Container>
        </ColumnLayout>
      </SpaceBetween>
    </Container>
  );
}

function TenantSettings() {
  const { user } = useAuthStore();
  const { t } = useTranslation();
  const [orgName, setOrgName] = useState('Acme Corporation');
  const [logoUrl, setLogoUrl] = useState('');
  const [primaryColor, setPrimaryColor] = useState('');

  return (
    <Container header={<Header variant="h2">{t('settings.orgSettings')}</Header>}>
      <SpaceBetween size="l">
        <Alert type="info">
          {t('settings.adminOnly')}
        </Alert>

        <FormField label={t('settings.orgName')}>
          <Input value={orgName} onChange={({ detail }) => setOrgName(detail.value)} />
        </FormField>

        <FormField label={t('settings.tenantId')}>
          <Input value={user?.tenantId || ''} disabled />
        </FormField>

        <Header variant="h3">{t('settings.branding')}</Header>

        <FormField label={t('settings.logoUrl')}>
          <Input value={logoUrl} placeholder="https://example.com/logo.png" onChange={({ detail }) => setLogoUrl(detail.value)} />
        </FormField>

        <FormField label={t('settings.primaryColor')}>
          <Input value={primaryColor} placeholder="#0073bb" onChange={({ detail }) => setPrimaryColor(detail.value)} />
        </FormField>

        <Box float="right">
          <Button variant="primary">{t('settings.saveOrgSettings')}</Button>
        </Box>
      </SpaceBetween>
    </Container>
  );
}

export default function SettingsPage() {
  const { t } = useTranslation();

  return (
    <SpaceBetween size="l">
      <Header variant="h1">{t('settings.title')}</Header>

      <Tabs
        tabs={[
          {
            id: 'profile',
            label: t('settings.profile'),
            content: <ProfileSettings />,
          },
          {
            id: 'preferences',
            label: t('settings.preferences'),
            content: <PreferencesSettings />,
          },
          {
            id: 'security',
            label: t('settings.security'),
            content: <SecuritySettings />,
          },
          {
            id: 'permissions',
            label: t('settings.permissions'),
            content: <PermissionSettings />,
          },
          {
            id: 'organization',
            label: t('settings.organization'),
            content: <TenantSettings />,
          },
        ]}
      />
    </SpaceBetween>
  );
}
