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

  const quickActions = [
    {
      id: '1',
      title: 'Create Dashboard',
      description: 'Build interactive dashboards with drag-and-drop widgets',
      href: '/dashboards',
      icon: 'dashboard',
    },
    {
      id: '2',
      title: 'Connect Data Source',
      description: 'Connect to databases, APIs, and file sources',
      href: '/datasources',
      icon: 'database',
    },
    {
      id: '3',
      title: 'Build Dataset',
      description: 'Create semantic models for your data',
      href: '/datasets',
      icon: 'table',
    },
    {
      id: '4',
      title: 'Generate Report',
      description: 'Create and schedule automated reports',
      href: '/reports',
      icon: 'file',
    },
  ];

  return (
    <SpaceBetween size="l">
      <Header
        variant="h1"
        description="Your enterprise business intelligence platform"
      >
        Welcome back, {user?.name || 'User'}
      </Header>

      <Container header={<Header variant="h2">Overview</Header>}>
        <ColumnLayout columns={4} variant="text-grid">
          <StatCard title="Dashboards" value={12} description="3 updated today" />
          <StatCard title="Reports" value={28} description="5 scheduled" />
          <StatCard title="Data Sources" value={8} description="All connected" />
          <StatCard title="Datasets" value={15} description="2 need refresh" />
        </ColumnLayout>
      </Container>

      <Header variant="h2">Quick Actions</Header>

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
                  Get started
                </Button>
              ),
            },
          ],
        }}
        items={quickActions}
        cardsPerRow={[{ cards: 1 }, { minWidth: 500, cards: 2 }, { minWidth: 900, cards: 4 }]}
      />

      <Container header={<Header variant="h2">Recent Activity</Header>}>
        <Box color="text-body-secondary" textAlign="center" padding="l">
          No recent activity to display
        </Box>
      </Container>
    </SpaceBetween>
  );
}
