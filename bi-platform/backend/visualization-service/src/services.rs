//! 业务逻辑服务层
//!
//! 处理仪表板和图表的核心业务逻辑

use std::sync::Arc;
use uuid::Uuid;

use crate::charts::{ChartConfig, ChartType};
use crate::dashboards::{
    Dashboard, DashboardLayout, DashboardSettings, DashboardTheme,
    GlobalFilter, GlobalFilterType, Widget, WidgetPosition, WidgetType,
};
use crate::handlers::WidgetPositionUpdate;
use crate::repositories::DashboardRepository;

/// 可视化服务错误
#[derive(Debug, thiserror::Error)]
pub enum VisualizationError {
    #[error("仪表板不存在: {0}")]
    DashboardNotFound(String),
    #[error("组件不存在: {0}")]
    WidgetNotFound(String),
    #[error("筛选器不存在: {0}")]
    FilterNotFound(String),
    #[error("验证失败: {0}")]
    ValidationError(String),
    #[error("存储错误: {0}")]
    StorageError(String),
    #[error("导出错误: {0}")]
    ExportError(String),
}

/// 可视化服务
pub struct VisualizationService {
    repository: Arc<DashboardRepository>,
}

impl VisualizationService {
    /// 创建可视化服务
    pub fn new(repository: Arc<DashboardRepository>) -> Self {
        Self { repository }
    }

    // ========================================================================
    // 仪表板操作
    // ========================================================================

    /// 创建仪表板
    pub async fn create_dashboard(
        &self,
        name: String,
        description: Option<String>,
        folder_id: Option<String>,
        tenant_id: String,
        user_id: String,
    ) -> Result<Dashboard, VisualizationError> {
        let mut dashboard = Dashboard::new(name, tenant_id, user_id);
        dashboard.description = description;
        dashboard.folder_id = folder_id;

        self.repository
            .save(&dashboard)
            .await
            .map_err(|e| VisualizationError::StorageError(e.to_string()))?;

        Ok(dashboard)
    }

    /// 获取仪表板
    pub async fn get_dashboard(&self, id: &str) -> Result<Option<Dashboard>, VisualizationError> {
        self.repository
            .find_by_id(id)
            .await
            .map_err(|e| VisualizationError::StorageError(e.to_string()))
    }

    /// 获取仪表板列表
    pub async fn list_dashboards(
        &self,
        tenant_id: &str,
        folder_id: Option<&str>,
        search: Option<&str>,
        page: u32,
        page_size: u32,
    ) -> Result<(Vec<Dashboard>, u64), VisualizationError> {
        self.repository
            .find_all(tenant_id, folder_id, search, page, page_size)
            .await
            .map_err(|e| VisualizationError::StorageError(e.to_string()))
    }

    /// 更新仪表板
    pub async fn update_dashboard(
        &self,
        id: &str,
        name: Option<String>,
        description: Option<String>,
        folder_id: Option<String>,
        layout: Option<DashboardLayout>,
        theme: Option<DashboardTheme>,
        settings: Option<DashboardSettings>,
    ) -> Result<Dashboard, VisualizationError> {
        let mut dashboard = self
            .repository
            .find_by_id(id)
            .await
            .map_err(|e| VisualizationError::StorageError(e.to_string()))?
            .ok_or_else(|| VisualizationError::DashboardNotFound(id.to_string()))?;

        if let Some(name) = name {
            dashboard.name = name;
        }
        if let Some(desc) = description {
            dashboard.description = Some(desc);
        }
        if let Some(fid) = folder_id {
            dashboard.folder_id = Some(fid);
        }
        if let Some(l) = layout {
            dashboard.layout = l;
        }
        if let Some(t) = theme {
            dashboard.theme = t;
        }
        if let Some(s) = settings {
            dashboard.settings = s;
        }

        dashboard.updated_at = chrono::Utc::now();
        dashboard.version += 1;

        self.repository
            .save(&dashboard)
            .await
            .map_err(|e| VisualizationError::StorageError(e.to_string()))?;

        Ok(dashboard)
    }

    /// 删除仪表板
    pub async fn delete_dashboard(&self, id: &str) -> Result<bool, VisualizationError> {
        self.repository
            .delete(id)
            .await
            .map_err(|e| VisualizationError::StorageError(e.to_string()))
    }

    /// 复制仪表板
    pub async fn duplicate_dashboard(
        &self,
        id: &str,
        user_id: &str,
    ) -> Result<Dashboard, VisualizationError> {
        let original = self
            .repository
            .find_by_id(id)
            .await
            .map_err(|e| VisualizationError::StorageError(e.to_string()))?
            .ok_or_else(|| VisualizationError::DashboardNotFound(id.to_string()))?;

        let now = chrono::Utc::now();
        let mut new_dashboard = original.clone();
        new_dashboard.id = Uuid::new_v4().to_string();
        new_dashboard.name = format!("{} (副本)", original.name);
        new_dashboard.version = 1;
        new_dashboard.is_published = false;
        new_dashboard.created_by = user_id.to_string();
        new_dashboard.created_at = now;
        new_dashboard.updated_at = now;

        // 重新生成所有组件 ID
        for widget in &mut new_dashboard.widgets {
            widget.id = Uuid::new_v4().to_string();
        }

        // 重新生成所有筛选器 ID
        for filter in &mut new_dashboard.global_filters {
            filter.id = Uuid::new_v4().to_string();
        }

        self.repository
            .save(&new_dashboard)
            .await
            .map_err(|e| VisualizationError::StorageError(e.to_string()))?;

        Ok(new_dashboard)
    }

    /// 发布仪表板
    pub async fn publish_dashboard(&self, id: &str) -> Result<Dashboard, VisualizationError> {
        let mut dashboard = self
            .repository
            .find_by_id(id)
            .await
            .map_err(|e| VisualizationError::StorageError(e.to_string()))?
            .ok_or_else(|| VisualizationError::DashboardNotFound(id.to_string()))?;

        // 验证仪表板配置
        dashboard
            .validate()
            .map_err(|e| VisualizationError::ValidationError(e.to_string()))?;

        dashboard.is_published = true;
        dashboard.updated_at = chrono::Utc::now();

        self.repository
            .save(&dashboard)
            .await
            .map_err(|e| VisualizationError::StorageError(e.to_string()))?;

        Ok(dashboard)
    }

    // ========================================================================
    // 组件操作
    // ========================================================================

    /// 添加组件
    pub async fn add_widget(
        &self,
        dashboard_id: &str,
        name: String,
        widget_type: String,
        position: WidgetPosition,
        chart_type: Option<ChartType>,
        chart_config: Option<ChartConfig>,
    ) -> Result<Widget, VisualizationError> {
        let mut dashboard = self
            .repository
            .find_by_id(dashboard_id)
            .await
            .map_err(|e| VisualizationError::StorageError(e.to_string()))?
            .ok_or_else(|| VisualizationError::DashboardNotFound(dashboard_id.to_string()))?;

        let wtype = match widget_type.as_str() {
            "chart" => WidgetType::Chart,
            "text" => WidgetType::Text {
                content: String::new(),
                format: crate::dashboards::TextFormat::Plain,
            },
            _ => WidgetType::Chart,
        };

        let mut widget = Widget::new(name, wtype, position);

        // 设置图表配置
        if let Some(ct) = chart_type {
            widget.chart_config = Some(ct.default_config());
        }
        if let Some(config) = chart_config {
            widget.chart_config = Some(config);
        }

        let widget_clone = widget.clone();
        dashboard.add_widget(widget);

        self.repository
            .save(&dashboard)
            .await
            .map_err(|e| VisualizationError::StorageError(e.to_string()))?;

        Ok(widget_clone)
    }

    /// 更新组件
    pub async fn update_widget(
        &self,
        dashboard_id: &str,
        widget_id: &str,
        name: Option<String>,
        position: Option<WidgetPosition>,
        chart_config: Option<ChartConfig>,
    ) -> Result<Widget, VisualizationError> {
        let mut dashboard = self
            .repository
            .find_by_id(dashboard_id)
            .await
            .map_err(|e| VisualizationError::StorageError(e.to_string()))?
            .ok_or_else(|| VisualizationError::DashboardNotFound(dashboard_id.to_string()))?;

        let widget = dashboard
            .widgets
            .iter_mut()
            .find(|w| w.id == widget_id)
            .ok_or_else(|| VisualizationError::WidgetNotFound(widget_id.to_string()))?;

        if let Some(n) = name {
            widget.name = n;
        }
        if let Some(p) = position {
            widget.position = p;
        }
        if let Some(c) = chart_config {
            widget.chart_config = Some(c);
        }

        let widget_clone = widget.clone();
        dashboard.updated_at = chrono::Utc::now();

        self.repository
            .save(&dashboard)
            .await
            .map_err(|e| VisualizationError::StorageError(e.to_string()))?;

        Ok(widget_clone)
    }

    /// 删除组件
    pub async fn delete_widget(
        &self,
        dashboard_id: &str,
        widget_id: &str,
    ) -> Result<bool, VisualizationError> {
        let mut dashboard = self
            .repository
            .find_by_id(dashboard_id)
            .await
            .map_err(|e| VisualizationError::StorageError(e.to_string()))?
            .ok_or_else(|| VisualizationError::DashboardNotFound(dashboard_id.to_string()))?;

        let removed = dashboard.remove_widget(widget_id);

        if removed.is_some() {
            self.repository
                .save(&dashboard)
                .await
                .map_err(|e| VisualizationError::StorageError(e.to_string()))?;
        }

        Ok(removed.is_some())
    }

    /// 批量更新组件位置
    pub async fn batch_update_positions(
        &self,
        dashboard_id: &str,
        updates: Vec<WidgetPositionUpdate>,
    ) -> Result<(), VisualizationError> {
        let mut dashboard = self
            .repository
            .find_by_id(dashboard_id)
            .await
            .map_err(|e| VisualizationError::StorageError(e.to_string()))?
            .ok_or_else(|| VisualizationError::DashboardNotFound(dashboard_id.to_string()))?;

        for update in updates {
            dashboard.update_widget_position(&update.widget_id, update.position);
        }

        self.repository
            .save(&dashboard)
            .await
            .map_err(|e| VisualizationError::StorageError(e.to_string()))?;

        Ok(())
    }

    // ========================================================================
    // 全局筛选器操作
    // ========================================================================

    /// 添加全局筛选器
    pub async fn add_global_filter(
        &self,
        dashboard_id: &str,
        name: String,
        field_id: String,
        filter_type: String,
        default_value: Option<serde_json::Value>,
        target_widgets: Vec<String>,
    ) -> Result<GlobalFilter, VisualizationError> {
        let mut dashboard = self
            .repository
            .find_by_id(dashboard_id)
            .await
            .map_err(|e| VisualizationError::StorageError(e.to_string()))?
            .ok_or_else(|| VisualizationError::DashboardNotFound(dashboard_id.to_string()))?;

        let ft = match filter_type.as_str() {
            "single_select" => GlobalFilterType::SingleSelect,
            "multi_select" => GlobalFilterType::MultiSelect,
            "date_range" => GlobalFilterType::DateRange,
            "number_range" => GlobalFilterType::NumberRange,
            "text" => GlobalFilterType::Text,
            _ => GlobalFilterType::SingleSelect,
        };

        let filter = GlobalFilter {
            id: Uuid::new_v4().to_string(),
            name,
            field_id,
            filter_type: ft,
            default_value,
            target_widgets,
            target_field: None,
        };

        let filter_clone = filter.clone();
        dashboard.global_filters.push(filter);
        dashboard.updated_at = chrono::Utc::now();

        self.repository
            .save(&dashboard)
            .await
            .map_err(|e| VisualizationError::StorageError(e.to_string()))?;

        Ok(filter_clone)
    }

    /// 删除全局筛选器
    pub async fn delete_global_filter(
        &self,
        dashboard_id: &str,
        filter_id: &str,
    ) -> Result<bool, VisualizationError> {
        let mut dashboard = self
            .repository
            .find_by_id(dashboard_id)
            .await
            .map_err(|e| VisualizationError::StorageError(e.to_string()))?
            .ok_or_else(|| VisualizationError::DashboardNotFound(dashboard_id.to_string()))?;

        let original_len = dashboard.global_filters.len();
        dashboard.global_filters.retain(|f| f.id != filter_id);

        let removed = dashboard.global_filters.len() < original_len;

        if removed {
            dashboard.updated_at = chrono::Utc::now();
            self.repository
                .save(&dashboard)
                .await
                .map_err(|e| VisualizationError::StorageError(e.to_string()))?;
        }

        Ok(removed)
    }

    // ========================================================================
    // 导出功能
    // ========================================================================

    /// 导出为 PDF
    pub async fn export_to_pdf(&self, dashboard_id: &str) -> Result<Vec<u8>, VisualizationError> {
        let _dashboard = self
            .repository
            .find_by_id(dashboard_id)
            .await
            .map_err(|e| VisualizationError::StorageError(e.to_string()))?
            .ok_or_else(|| VisualizationError::DashboardNotFound(dashboard_id.to_string()))?;

        // TODO: 实现 PDF 导出
        // 使用 headless Chrome 或类似工具渲染仪表板并导出为 PDF
        Err(VisualizationError::ExportError(
            "PDF 导出功能尚未实现".to_string(),
        ))
    }

    /// 导出为图片
    pub async fn export_to_image(
        &self,
        dashboard_id: &str,
        _format: &str,
    ) -> Result<Vec<u8>, VisualizationError> {
        let _dashboard = self
            .repository
            .find_by_id(dashboard_id)
            .await
            .map_err(|e| VisualizationError::StorageError(e.to_string()))?
            .ok_or_else(|| VisualizationError::DashboardNotFound(dashboard_id.to_string()))?;

        // TODO: 实现图片导出
        // 使用 headless Chrome 或类似工具渲染仪表板并导出为图片
        Err(VisualizationError::ExportError(
            "图片导出功能尚未实现".to_string(),
        ))
    }

    // ========================================================================
    // 数据查询
    // ========================================================================

    /// 获取组件数据
    pub async fn get_widget_data(
        &self,
        _dashboard_id: &str,
        _widget_id: &str,
        _filters: Option<Vec<FilterValue>>,
    ) -> Result<WidgetData, VisualizationError> {
        // TODO: 实现数据查询
        // 1. 获取组件配置
        // 2. 解析数据配置
        // 3. 构建查询请求
        // 4. 调用查询引擎
        // 5. 格式化返回数据

        Ok(WidgetData {
            columns: vec![],
            rows: vec![],
            total_count: 0,
        })
    }

    /// 刷新仪表板数据
    pub async fn refresh_dashboard_data(
        &self,
        dashboard_id: &str,
        filters: Option<Vec<FilterValue>>,
    ) -> Result<DashboardData, VisualizationError> {
        let dashboard = self
            .repository
            .find_by_id(dashboard_id)
            .await
            .map_err(|e| VisualizationError::StorageError(e.to_string()))?
            .ok_or_else(|| VisualizationError::DashboardNotFound(dashboard_id.to_string()))?;

        let mut widget_data = Vec::new();

        for widget in &dashboard.widgets {
            let data = self
                .get_widget_data(dashboard_id, &widget.id, filters.clone())
                .await?;
            widget_data.push((widget.id.clone(), data));
        }

        Ok(DashboardData {
            dashboard_id: dashboard_id.to_string(),
            widgets: widget_data,
            refreshed_at: chrono::Utc::now(),
        })
    }
}

/// 筛选器值
#[derive(Debug, Clone)]
pub struct FilterValue {
    pub field_id: String,
    pub value: serde_json::Value,
}

/// 组件数据
#[derive(Debug, Clone)]
pub struct WidgetData {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<serde_json::Value>>,
    pub total_count: u64,
}

/// 仪表板数据
#[derive(Debug)]
pub struct DashboardData {
    pub dashboard_id: String,
    pub widgets: Vec<(String, WidgetData)>,
    pub refreshed_at: chrono::DateTime<chrono::Utc>,
}

impl Default for VisualizationService {
    fn default() -> Self {
        Self::new(Arc::new(DashboardRepository::new()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_create_dashboard() {
        let service = VisualizationService::default();

        let dashboard = service
            .create_dashboard(
                "Test Dashboard".to_string(),
                Some("Test description".to_string()),
                None,
                "tenant_1".to_string(),
                "user_1".to_string(),
            )
            .await
            .unwrap();

        assert_eq!(dashboard.name, "Test Dashboard");
        assert_eq!(dashboard.description, Some("Test description".to_string()));
    }

    #[tokio::test]
    async fn test_duplicate_dashboard() {
        let service = VisualizationService::default();

        let original = service
            .create_dashboard(
                "Original".to_string(),
                None,
                None,
                "tenant_1".to_string(),
                "user_1".to_string(),
            )
            .await
            .unwrap();

        let duplicate = service
            .duplicate_dashboard(&original.id, "user_2")
            .await
            .unwrap();

        assert_ne!(duplicate.id, original.id);
        assert_eq!(duplicate.name, "Original (副本)");
        assert_eq!(duplicate.created_by, "user_2");
    }
}
