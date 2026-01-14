import {
  Box,
  Cards,
  Header,
  Link,
  SpaceBetween,
  Container,
  ColumnLayout,
  Button,
} from '@cloudscape-design/components';
import { useNavigate } from 'react-router-dom';
import { useTranslation } from 'react-i18next';
import { useAuthStore } from '@stores/authStore';

interface StatCardProps {
  title: string;
  value: string | number;
  description?: string;
}

function StatCard({ title, value, description }: StatCardProps) {
  return (
    <Box>
      <Box color="text-label" fontSize="body-s">
        {title}
      </Box>
      <Box fontSize="display-l" fontWeight="bold">
        {value}
      </Box>
      {description && (
        <Box color="text-body-secondary" fontSize="body-s">
          {description}
        </Box>
      )}
    </Box>
  );
}

export default function HomePage() {
  const navigate = useNavigate();
  const { user } = useAuthStore();
  const { t } = useTranslation();

  const quickActions = [
    {
      id: '1',
      title: t('dashboard.create'),
      description: t('dashboard.noWidgets'),
      href: '/dashboards',
      icon: 'dashboard',
    },
    {
      id: '2',
      title: t('datasource.create'),
      description: t('datasource.testConnection'),
      href: '/datasources',
      icon: 'database',
    },
    {
      id: '3',
      title: t('dataset.create'),
      description: t('dataset.fields'),
      href: '/datasets',
      icon: 'table',
    },
    {
      id: '4',
      title: t('report.create'),
      description: t('report.schedule'),
      href: '/reports',
      icon: 'file',
    },
  ];

  return (
    <SpaceBetween size="l">
      <Header
        variant="h1"
        description={t('home.subtitle')}
      >
        {t('home.welcome')}, {user?.name || 'User'}
      </Header>

      <Container header={<Header variant="h2">{t('home.quickStart')}</Header>}>
        <ColumnLayout columns={4} variant="text-grid">
          <StatCard title={t('home.stats.dashboards')} value={12} />
          <StatCard title={t('home.stats.reports')} value={28} />
          <StatCard title={t('home.stats.datasources')} value={8} />
          <StatCard title={t('home.stats.datasets')} value={15} />
        </ColumnLayout>
      </Container>

      <Header variant="h2">{t('home.quickStart')}</Header>

      <Cards
        cardDefinition={{
          header: (item) => (
            <Link
              fontSize="heading-m"
              onFollow={(e) => {
                e.preventDefault();
                navigate(item.href);
              }}
            >
              {item.title}
            </Link>
          ),
          sections: [
            {
              id: 'description',
              content: (item) => item.description,
            },
            {
              id: 'action',
              content: (item) => (
                <Button
                  variant="link"
                  onClick={() => navigate(item.href)}
                >
                  {t('common.create')}
                </Button>
              ),
            },
          ],
        }}
        items={quickActions}
        cardsPerRow={[{ cards: 1 }, { minWidth: 500, cards: 2 }, { minWidth: 900, cards: 4 }]}
      />

      <Container header={<Header variant="h2">{t('home.recentDashboards')}</Header>}>
        <Box color="text-body-secondary" textAlign="center" padding="l">
          {t('common.noData')}
        </Box>
      </Container>
    </SpaceBetween>
  );
}
