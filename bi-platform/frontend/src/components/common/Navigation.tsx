import { SideNavigation, SideNavigationProps } from '@cloudscape-design/components';
import { useNavigate, useLocation } from 'react-router-dom';

const navigationItems: SideNavigationProps.Item[] = [
  {
    type: 'section',
    text: 'Analytics',
    items: [
      { type: 'link', text: 'Home', href: '/' },
      { type: 'link', text: 'Dashboards', href: '/dashboards' },
      { type: 'link', text: 'Reports', href: '/reports' },
      { type: 'link', text: 'AI 助手', href: '/nlq' },
    ],
  },
  {
    type: 'section',
    text: 'Data',
    items: [
      { type: 'link', text: 'Data Sources', href: '/datasources' },
      { type: 'link', text: 'Datasets', href: '/datasets' },
      { type: 'link', text: 'ETL Designer', href: '/etl' },
    ],
  },
  {
    type: 'section',
    text: 'Configuration',
    items: [
      { type: 'link', text: 'Settings', href: '/settings' },
    ],
  },
];

export default function Navigation() {
  const navigate = useNavigate();
  const location = useLocation();

  return (
    <SideNavigation
      header={{
        href: '/',
        text: 'InsightFlow',
      }}
      items={navigationItems}
      activeHref={location.pathname}
      onFollow={(event) => {
        if (!event.detail.external) {
          event.preventDefault();
          navigate(event.detail.href);
        }
      }}
    />
  );
}
