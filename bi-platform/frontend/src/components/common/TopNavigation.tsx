import { TopNavigation as CloudscapeTopNav } from '@cloudscape-design/components';
import { useAuthStore } from '@stores/authStore';
import { useNavigate } from 'react-router-dom';
import { useTranslation } from 'react-i18next';

export default function TopNavigation() {
  const { user, isAuthenticated, logout } = useAuthStore();
  const navigate = useNavigate();
  const { t } = useTranslation();

  const handleSignOut = () => {
    logout();
    navigate('/login');
  };

  return (
    <CloudscapeTopNav
      identity={{
        href: '/',
        title: 'InsightFlow',
        logo: {
          src: '/logo.svg',
          alt: 'InsightFlow Logo',
        },
      }}
      utilities={
        isAuthenticated
          ? [
              {
                type: 'button',
                iconName: 'notification',
                title: t('nav.notifications'),
                ariaLabel: t('nav.notifications'),
                badge: true,
                disableUtilityCollapse: false,
              },
              {
                type: 'menu-dropdown',
                iconName: 'settings',
                ariaLabel: t('nav.settings'),
                title: t('nav.settings'),
                items: [
                  { id: 'settings', text: t('nav.settings') },
                  { id: 'preferences', text: t('settings.preferences') },
                ],
                onItemClick: ({ detail }) => {
                  if (detail.id === 'settings') {
                    navigate('/settings');
                  } else if (detail.id === 'preferences') {
                    navigate('/settings');
                  }
                },
              },
              {
                type: 'menu-dropdown',
                text: user?.name || 'User',
                description: user?.email,
                iconName: 'user-profile',
                items: [
                  { id: 'profile', text: t('nav.profile') },
                  { id: 'signout', text: t('auth.logout') },
                ],
                onItemClick: ({ detail }) => {
                  if (detail.id === 'profile') {
                    navigate('/settings');
                  } else if (detail.id === 'signout') {
                    handleSignOut();
                  }
                },
              },
            ]
          : []
      }
    />
  );
}
