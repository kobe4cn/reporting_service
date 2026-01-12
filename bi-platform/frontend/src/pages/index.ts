/**
 * 页面组件统一导出
 */

// 认证
import LoginPage from './LoginPage';
export { LoginPage };

// 首页
import HomePage from './HomePage';
export { HomePage };

// 数据源
import DataSourceListPage from './DataSourceListPage';
export { DataSourceListPage };

// 数据集
import DatasetListPage from './DatasetListPage';
import DataModelingPage from './DataModelingPage';
export { DatasetListPage, DataModelingPage };

// SQL 查询
import SQLQueryPage from './SQLQueryPage';
export { SQLQueryPage };

// 仪表板
import DashboardListPage from './DashboardListPage';
import DashboardEditorPage from './DashboardEditorPage';
export { DashboardListPage, DashboardEditorPage };

// 报表
import ReportListPage from './ReportListPage';
export { ReportListPage };

// NLQ
import NLQPage from './NLQPage';
export { NLQPage };

// 设置
import SettingsPage from './SettingsPage';
export { SettingsPage };

// ETL 设计器
import ETLDesignerPage from './ETLDesignerPage';
export { ETLDesignerPage };
