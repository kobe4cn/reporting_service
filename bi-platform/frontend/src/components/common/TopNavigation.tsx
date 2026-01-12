import { TopNavigation as CloudscapeTopNav } from '@cloudscape-design/components';
import { useAuthStore } from '@stores/authStore';
import { useNavigate } from 'react-router-dom';

export default function TopNavigation() {
  const { user, isAuthenticated, logout } = useAuthStore();
  const navigate = useNavigate();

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
                title: 'Notifications',
                ariaLabel: 'Notifications',
                badge: true,
                disableUtilityCollapse: false,
              },
              {
                type: 'menu-dropdown',
                iconName: 'settings',
                ariaLabel: 'Settings',
                title: 'Settings',
                items: [
                  { id: 'settings', text: 'Settings' },
                  { id: 'preferences', text: 'Preferences' },
                ],
                onItemClick: ({ detail }) => {
                  if (detail.id === 'settings') {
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
                  { id: 'profile', text: 'Profile' },
                  { id: 'signout', text: 'Sign out' },
                ],
                onItemClick: ({ detail }) => {
                  if (detail.id === 'signout') {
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
