import { BrowserRouter, Routes, Route, Navigate } from 'react-router-dom';
import { AppLayout } from '@cloudscape-design/components';
import { useAuthStore } from '@stores/authStore';

// Pages
import LoginPage from '@pages/LoginPage';
import HomePage from '@pages/HomePage';
import DashboardListPage from '@pages/DashboardListPage';
import DashboardEditorPage from '@pages/DashboardEditorPage';
import DataSourceListPage from '@pages/DataSourceListPage';
import DatasetListPage from '@pages/DatasetListPage';
import DatasetCreatePage from '@pages/DatasetCreatePage';
import DataModelingPage from '@pages/DataModelingPage';
import ReportListPage from '@pages/ReportListPage';
import SettingsPage from '@pages/SettingsPage';
import RolesPage from '@pages/settings/RolesPage';
import PermissionsPage from '@pages/settings/PermissionsPage';
import NLQPage from '@pages/NLQPage';
import ETLDesignerPage from '@pages/ETLDesignerPage';

// Components
import Navigation from '@components/common/Navigation';
import TopNavigation from '@components/common/TopNavigation';

function ProtectedRoute({ children }: { children: React.ReactNode }) {
  const isAuthenticated = useAuthStore((state) => state.isAuthenticated);

  if (!isAuthenticated) {
    return <Navigate to="/login" replace />;
  }

  return <>{children}</>;
}

function AppRoutes() {
  return (
    <Routes>
      <Route path="/login" element={<LoginPage />} />

      {/* Protected Routes */}
      <Route
        path="/*"
        element={
          <ProtectedRoute>
            <AppLayout
              navigation={<Navigation />}
              content={
                <Routes>
                  <Route path="/" element={<HomePage />} />
                  <Route path="/dashboards" element={<DashboardListPage />} />
                  <Route path="/dashboards/new" element={<DashboardEditorPage />} />
                  <Route path="/dashboards/:id" element={<DashboardEditorPage />} />
                  <Route path="/dashboards/:id/edit" element={<DashboardEditorPage />} />
                  <Route path="/datasources" element={<DataSourceListPage />} />
                  <Route path="/datasets" element={<DatasetListPage />} />
                  <Route path="/datasets/new" element={<DatasetCreatePage />} />
                  <Route path="/datasets/:id" element={<DataModelingPage />} />
                  <Route path="/datasets/:id/edit" element={<DataModelingPage />} />
                  <Route path="/reports" element={<ReportListPage />} />
                  <Route path="/nlq" element={<NLQPage />} />
                  <Route path="/etl" element={<ETLDesignerPage />} />
                  <Route path="/etl/:id" element={<ETLDesignerPage />} />
                  <Route path="/settings" element={<SettingsPage />} />
                  <Route path="/settings/roles" element={<RolesPage />} />
                  <Route path="/settings/permissions" element={<PermissionsPage />} />
                </Routes>
              }
              toolsHide
            />
          </ProtectedRoute>
        }
      />
    </Routes>
  );
}

export default function App() {
  return (
    <BrowserRouter
      future={{
        v7_startTransition: true,
        v7_relativeSplatPath: true,
      }}
    >
      <TopNavigation />
      <AppRoutes />
    </BrowserRouter>
  );
}
