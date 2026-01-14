import { useState } from 'react';
import {
  Box,
  Button,
  Container,
  Form,
  FormField,
  Header,
  Input,
  SpaceBetween,
  Alert,
} from '@cloudscape-design/components';
import { useAuthStore } from '@stores/authStore';
import { useNavigate } from 'react-router-dom';
import { useTranslation } from 'react-i18next';
import { OAuthButtonGroup } from '@/components/auth';
import type { OAuthProviderType } from '@/components/auth';
import { authService } from '@/services/auth.service';

const OAUTH_PROVIDERS: OAuthProviderType[] = ['google', 'github', 'azure'];

export default function LoginPage() {
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [oauthLoading, setOauthLoading] = useState<OAuthProviderType | null>(null);
  const { login, isLoading } = useAuthStore();
  const navigate = useNavigate();
  const { t } = useTranslation();

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);

    try {
      await login(email, password);
      navigate('/');
    } catch {
      setError(t('auth.invalidCredentials'));
    }
  };

  const handleOAuthLogin = async (provider: OAuthProviderType) => {
    setError(null);
    setOauthLoading(provider);

    try {
      await authService.initiateOAuthLogin(provider);
    } catch {
      setError(`Failed to initiate ${provider} login. Please try again.`);
      setOauthLoading(null);
    }
  };

  return (
    <Box padding="xxxl">
      <div style={{ maxWidth: '400px', margin: '100px auto' }}>
        <Container>
          <form onSubmit={handleSubmit}>
            <Form
              header={
                <Header variant="h1" description={t('auth.signInTitle')}>
                  InsightFlow
                </Header>
              }
              actions={
                <SpaceBetween direction="horizontal" size="xs">
                  <Button variant="primary" loading={isLoading} formAction="submit">
                    {t('auth.signInButton')}
                  </Button>
                </SpaceBetween>
              }
            >
              <SpaceBetween direction="vertical" size="l">
                {error && <Alert type="error">{error}</Alert>}

                <FormField label={t('auth.email')}>
                  <Input
                    type="email"
                    value={email}
                    onChange={({ detail }) => setEmail(detail.value)}
                    placeholder={t('auth.email')}
                    autoFocus
                  />
                </FormField>

                <FormField label={t('auth.password')}>
                  <Input
                    type="password"
                    value={password}
                    onChange={({ detail }) => setPassword(detail.value)}
                    placeholder={t('auth.password')}
                  />
                </FormField>

                <div style={{
                  display: 'flex',
                  alignItems: 'center',
                  margin: '8px 0',
                  gap: '16px'
                }}>
                  <div style={{ flex: 1, height: '1px', backgroundColor: '#e9ebed' }} />
                  <span style={{ color: '#5f6b7a', fontSize: '14px' }}>{t('auth.or')}</span>
                  <div style={{ flex: 1, height: '1px', backgroundColor: '#e9ebed' }} />
                </div>

                <OAuthButtonGroup
                  providers={OAUTH_PROVIDERS}
                  onProviderClick={handleOAuthLogin}
                  disabled={isLoading}
                  loadingProvider={oauthLoading}
                />
              </SpaceBetween>
            </Form>
          </form>
        </Container>
      </div>
    </Box>
  );
}
