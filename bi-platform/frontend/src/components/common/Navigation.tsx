import { SideNavigation, SideNavigationProps } from '@cloudscape-design/components';
import { useNavigate, useLocation } from 'react-router-dom';
import { useTranslation } from 'react-i18next';

export default function Navigation() {
  const navigate = useNavigate();
  const location = useLocation();
  const { t } = useTranslation();

  const navigationItems: SideNavigationProps.Item[] = [
    {
      type: 'section',
      text: t('nav.home'),
      items: [
        { type: 'link', text: t('nav.home'), href: '/' },
        { type: 'link', text: t('nav.dashboards'), href: '/dashboards' },
        { type: 'link', text: t('nav.reports'), href: '/reports' },
        { type: 'link', text: t('nav.nlq'), href: '/nlq' },
      ],
    },
    {
      type: 'section',
      text: t('nav.datasources'),
      items: [
        { type: 'link', text: t('nav.datasources'), href: '/datasources' },
        { type: 'link', text: t('nav.datasets'), href: '/datasets' },
        { type: 'link', text: t('nav.etl'), href: '/etl' },
      ],
    },
    {
      type: 'section',
      text: t('nav.settings'),
      items: [
        { type: 'link', text: t('nav.settings'), href: '/settings' },
      ],
    },
  ];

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
