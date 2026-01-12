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
import ReportListPage from '@pages/ReportListPage';
import SettingsPage from '@pages/SettingsPage';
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
                  <Route path="/dashboards/:id" element={<DashboardEditorPage />} />
                  <Route path="/datasources" element={<DataSourceListPage />} />
                  <Route path="/datasets" element={<DatasetListPage />} />
                  <Route path="/reports" element={<ReportListPage />} />
                  <Route path="/nlq" element={<NLQPage />} />
                  <Route path="/etl" element={<ETLDesignerPage />} />
                  <Route path="/etl/:id" element={<ETLDesignerPage />} />
                  <Route path="/settings" element={<SettingsPage />} />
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
    <BrowserRouter>
      <TopNavigation />
      <AppRoutes />
    </BrowserRouter>
  );
}
