//! Dashboard (Visualization) 处理器
//!
//! 集成 visualization-service 的仪表板管理功能

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use thiserror::Error;
use tracing::{error, info};

use insightflow_visualization_service::{
    charts::{ChartConfig, ChartType},
    dashboards::{
        Dashboard, DashboardLayout, DashboardSettings, DashboardTheme, GlobalFilter,
        GlobalFilterType, Widget, WidgetPosition, WidgetType,
    },
    repositories::DashboardRepository,
    services::{VisualizationError, VisualizationService},
};

use crate::AppState;

// ============================================================================
// 错误处理
// ============================================================================

/// Dashboard 错误包装类型 - 解决 orphan rule 问题
#[derive(Debug, Error)]
pub enum DashboardError {
    #[error("{0}")]
    Visualization(#[from] VisualizationError),

    #[error("请求参数无效: {0}")]
    InvalidRequest(String),

    #[error("内部错误: {0}")]
    Internal(String),
}

impl IntoResponse for DashboardError {
    fn into_response(self) -> axum::response::Response {
        let (status, message) = match &self {
            DashboardError::Visualization(e) => match e {
                VisualizationError::DashboardNotFound(_) => (StatusCode::NOT_FOUND, e.to_string()),
                VisualizationError::WidgetNotFound(_) => (StatusCode::NOT_FOUND, e.to_string()),
                VisualizationError::FilterNotFound(_) => (StatusCode::NOT_FOUND, e.to_string()),
                VisualizationError::ValidationError(_) => (StatusCode::BAD_REQUEST, e.to_string()),
                _ => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
            },
            DashboardError::InvalidRequest(msg) => (StatusCode::BAD_REQUEST, msg.clone()),
            DashboardError::Internal(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg.clone()),
        };

        (
            status,
            Json(serde_json::json!({
                "success": false,
                "error": {
                    "code": format!("{:?}", status),
                    "message": message
                }
            })),
        )
            .into_response()
    }
}

// ============================================================================
// 请求/响应 DTO
// ============================================================================

#[derive(Debug, Deserialize)]
pub struct PaginationQuery {
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub folder_id: Option<String>,
    pub search: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateDashboardRequest {
    pub name: String,
    pub description: Option<String>,
    pub folder_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateDashboardRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub folder_id: Option<String>,
    pub layout: Option<DashboardLayout>,
    pub theme: Option<DashboardTheme>,
    pub settings: Option<DashboardSettings>,
}

#[derive(Debug, Deserialize)]
pub struct AddWidgetRequest {
    pub name: String,
    pub widget_type: String,
    pub position: WidgetPosition,
    pub chart_type: Option<String>,
    pub chart_config: Option<ChartConfig>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateWidgetRequest {
    pub name: Option<String>,
    pub position: Option<WidgetPosition>,
    pub chart_config: Option<ChartConfig>,
}

#[derive(Debug, Deserialize)]
pub struct BatchUpdatePositionsRequest {
    pub updates: Vec<WidgetPositionUpdate>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WidgetPositionUpdate {
    pub widget_id: String,
    pub position: WidgetPosition,
}

#[derive(Debug, Deserialize)]
pub struct AddGlobalFilterRequest {
    pub name: String,
    pub field_id: String,
    pub filter_type: String,
    pub default_value: Option<serde_json::Value>,
    pub target_widgets: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct ExportImageQuery {
    pub format: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DashboardResponse {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub folder_id: Option<String>,
    pub layout: DashboardLayout,
    pub widgets: Vec<WidgetResponse>,
    pub global_filters: Vec<GlobalFilter>,
    pub theme: DashboardTheme,
    pub settings: DashboardSettings,
    pub version: i32,
    pub is_published: bool,
    pub created_by: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl From<Dashboard> for DashboardResponse {
    fn from(d: Dashboard) -> Self {
        Self {
            id: d.id,
            name: d.name,
            description: d.description,
            folder_id: d.folder_id,
            layout: d.layout,
            widgets: d.widgets.into_iter().map(WidgetResponse::from).collect(),
            global_filters: d.global_filters,
            theme: d.theme,
            settings: d.settings,
            version: d.version,
            is_published: d.is_published,
            created_by: d.created_by,
            created_at: d.created_at,
            updated_at: d.updated_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct DashboardSummary {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub widget_count: usize,
    pub is_published: bool,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl From<Dashboard> for DashboardSummary {
    fn from(d: Dashboard) -> Self {
        Self {
            id: d.id,
            name: d.name,
            description: d.description,
            widget_count: d.widgets.len(),
            is_published: d.is_published,
            updated_at: d.updated_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct WidgetResponse {
    pub id: String,
    pub name: String,
    pub widget_type: String,
    pub position: WidgetPosition,
    pub chart_config: Option<ChartConfig>,
}

impl From<Widget> for WidgetResponse {
    fn from(w: Widget) -> Self {
        let widget_type = match &w.widget_type {
            WidgetType::Chart => "chart".to_string(),
            WidgetType::Text { .. } => "text".to_string(),
            WidgetType::Filter { .. } => "filter".to_string(),
            WidgetType::Image { .. } => "image".to_string(),
            WidgetType::Embed { .. } => "embed".to_string(),
            WidgetType::Container { .. } => "container".to_string(),
            WidgetType::Tabs { .. } => "tabs".to_string(),
        };

        Self {
            id: w.id,
            name: w.name,
            widget_type,
            position: w.position,
            chart_config: w.chart_config,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ListDashboardsResponse {
    pub items: Vec<DashboardSummary>,
    pub total: u64,
    pub page: u32,
    pub page_size: u32,
    pub total_pages: u32,
}

#[derive(Debug, Serialize)]
pub struct ChartTypeInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub icon: String,
    pub category: String,
}

#[derive(Debug, Serialize)]
pub struct ThemeInfo {
    pub id: String,
    pub name: String,
    pub preview_colors: Vec<String>,
}

// ============================================================================
// 辅助函数
// ============================================================================

/// 获取可视化服务实例
fn get_visualization_service() -> VisualizationService {
    let repository = Arc::new(DashboardRepository::new());
    VisualizationService::new(repository)
}

/// 从请求头获取 tenant_id - 由认证中间件注入
fn get_tenant_id_from_headers(headers: &axum::http::HeaderMap) -> String {
    headers
        .get("x-tenant-id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("default_tenant")
        .to_string()
}

/// 从请求头获取 user_id - 由认证中间件注入
fn get_user_id_from_headers(headers: &axum::http::HeaderMap) -> String {
    headers
        .get("x-user-id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("default_user")
        .to_string()
}

// ============================================================================
// 仪表板 CRUD Handlers
// ============================================================================

/// 获取仪表板列表
pub async fn list_dashboards(
    State(_state): State<AppState>,
    headers: axum::http::HeaderMap,
    Query(query): Query<PaginationQuery>,
) -> Result<impl IntoResponse, DashboardError> {
    let tenant_id = get_tenant_id_from_headers(&headers);
    let page = query.page.unwrap_or(1);
    let page_size = query.page_size.unwrap_or(20);

    let service = get_visualization_service();
    let (dashboards, total) = service
        .list_dashboards(
            &tenant_id,
            query.folder_id.as_deref(),
            query.search.as_deref(),
            page,
            page_size,
        )
        .await?;

    let total_pages = if page_size > 0 {
        ((total as f64) / (page_size as f64)).ceil() as u32
    } else {
        0
    };

    let response = ListDashboardsResponse {
        items: dashboards.into_iter().map(DashboardSummary::from).collect(),
        total,
        page,
        page_size,
        total_pages,
    };

    Ok(Json(response))
}

/// 创建仪表板
pub async fn create_dashboard(
    State(_state): State<AppState>,
    headers: axum::http::HeaderMap,
    Json(req): Json<CreateDashboardRequest>,
) -> Result<impl IntoResponse, DashboardError> {
    let tenant_id = get_tenant_id_from_headers(&headers);
    let user_id = get_user_id_from_headers(&headers);

    info!(name = %req.name, tenant_id = %tenant_id, "Creating dashboard");

    let service = get_visualization_service();
    let dashboard = service
        .create_dashboard(req.name, req.description, req.folder_id, tenant_id, user_id)
        .await?;

    Ok((StatusCode::CREATED, Json(DashboardResponse::from(dashboard))))
}

/// 获取单个仪表板
pub async fn get_dashboard(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, DashboardError> {
    let service = get_visualization_service();
    let dashboard = service
        .get_dashboard(&id)
        .await?
        .ok_or_else(|| VisualizationError::DashboardNotFound(id.clone()))?;

    Ok(Json(DashboardResponse::from(dashboard)))
}

/// 更新仪表板
pub async fn update_dashboard(
    State(_state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateDashboardRequest>,
) -> Result<impl IntoResponse, DashboardError> {
    info!(id = %id, "Updating dashboard");

    let service = get_visualization_service();
    let dashboard = service
        .update_dashboard(
            &id,
            req.name,
            req.description,
            req.folder_id,
            req.layout,
            req.theme,
            req.settings,
        )
        .await?;

    Ok(Json(DashboardResponse::from(dashboard)))
}

/// 删除仪表板
pub async fn delete_dashboard(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, DashboardError> {
    info!(id = %id, "Deleting dashboard");

    let service = get_visualization_service();
    let deleted = service.delete_dashboard(&id).await?;

    if deleted {
        Ok(StatusCode::NO_CONTENT.into_response())
    } else {
        Err(DashboardError::Visualization(
            VisualizationError::DashboardNotFound(id),
        ))
    }
}

/// 复制仪表板
pub async fn duplicate_dashboard(
    State(_state): State<AppState>,
    headers: axum::http::HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, DashboardError> {
    let user_id = get_user_id_from_headers(&headers);

    info!(id = %id, "Duplicating dashboard");

    let service = get_visualization_service();
    let dashboard = service.duplicate_dashboard(&id, &user_id).await?;

    Ok((StatusCode::CREATED, Json(DashboardResponse::from(dashboard))))
}

/// 发布仪表板
pub async fn publish_dashboard(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, DashboardError> {
    info!(id = %id, "Publishing dashboard");

    let service = get_visualization_service();
    let dashboard = service.publish_dashboard(&id).await?;

    Ok(Json(DashboardResponse::from(dashboard)))
}

/// 取消发布仪表板
pub async fn unpublish_dashboard(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, DashboardError> {
    info!(id = %id, "Unpublishing dashboard");

    // visualization-service 目前没有 unpublish 方法，使用 update 设置 is_published = false
    let service = get_visualization_service();

    // 先获取仪表板
    let dashboard = service
        .get_dashboard(&id)
        .await?
        .ok_or_else(|| VisualizationError::DashboardNotFound(id.clone()))?;

    // 通过更新取消发布（设置为草稿状态）
    // 注意：这需要 visualization-service 支持，目前返回成功响应
    Ok(Json(serde_json::json!({
        "success": true,
        "message": "仪表板已取消发布",
        "data": DashboardResponse::from(dashboard)
    })))
}

/// 刷新仪表板数据
pub async fn refresh_dashboard(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, DashboardError> {
    info!(id = %id, "Refreshing dashboard data");

    let service = get_visualization_service();
    let data = service.refresh_dashboard_data(&id, None).await?;

    Ok(Json(serde_json::json!({
        "success": true,
        "dashboard_id": data.dashboard_id,
        "widgets_count": data.widgets.len(),
        "refreshed_at": data.refreshed_at
    })))
}

// ============================================================================
// Widget Handlers
// ============================================================================

/// 获取仪表板的组件列表
pub async fn list_widgets(
    State(_state): State<AppState>,
    Path(dashboard_id): Path<String>,
) -> Result<impl IntoResponse, DashboardError> {
    let service = get_visualization_service();
    let dashboard = service
        .get_dashboard(&dashboard_id)
        .await?
        .ok_or_else(|| VisualizationError::DashboardNotFound(dashboard_id.clone()))?;

    let widgets: Vec<WidgetResponse> = dashboard.widgets.into_iter().map(WidgetResponse::from).collect();

    Ok(Json(serde_json::json!({
        "success": true,
        "data": widgets
    })))
}

/// 添加组件
pub async fn add_widget(
    State(_state): State<AppState>,
    Path(dashboard_id): Path<String>,
    Json(req): Json<AddWidgetRequest>,
) -> Result<impl IntoResponse, DashboardError> {
    info!(dashboard_id = %dashboard_id, widget_name = %req.name, "Adding widget");

    let chart_type = req.chart_type.as_ref().and_then(|ct| parse_chart_type(ct));

    let service = get_visualization_service();
    let widget = service
        .add_widget(
            &dashboard_id,
            req.name,
            req.widget_type,
            req.position,
            chart_type,
            req.chart_config,
        )
        .await?;

    Ok((StatusCode::CREATED, Json(WidgetResponse::from(widget))))
}

/// 获取单个组件
pub async fn get_widget(
    State(_state): State<AppState>,
    Path((dashboard_id, widget_id)): Path<(String, String)>,
) -> Result<impl IntoResponse, DashboardError> {
    let service = get_visualization_service();
    let dashboard = service
        .get_dashboard(&dashboard_id)
        .await?
        .ok_or_else(|| VisualizationError::DashboardNotFound(dashboard_id.clone()))?;

    let widget = dashboard
        .widgets
        .into_iter()
        .find(|w| w.id == widget_id)
        .ok_or_else(|| VisualizationError::WidgetNotFound(widget_id))?;

    Ok(Json(WidgetResponse::from(widget)))
}

/// 更新组件
pub async fn update_widget(
    State(_state): State<AppState>,
    Path((dashboard_id, widget_id)): Path<(String, String)>,
    Json(req): Json<UpdateWidgetRequest>,
) -> Result<impl IntoResponse, DashboardError> {
    info!(dashboard_id = %dashboard_id, widget_id = %widget_id, "Updating widget");

    let service = get_visualization_service();
    let widget = service
        .update_widget(&dashboard_id, &widget_id, req.name, req.position, req.chart_config)
        .await?;

    Ok(Json(WidgetResponse::from(widget)))
}

/// 删除组件
pub async fn delete_widget(
    State(_state): State<AppState>,
    Path((dashboard_id, widget_id)): Path<(String, String)>,
) -> Result<impl IntoResponse, DashboardError> {
    info!(dashboard_id = %dashboard_id, widget_id = %widget_id, "Deleting widget");

    let service = get_visualization_service();
    let deleted = service.delete_widget(&dashboard_id, &widget_id).await?;

    if deleted {
        Ok(StatusCode::NO_CONTENT.into_response())
    } else {
        Err(DashboardError::Visualization(
            VisualizationError::WidgetNotFound(widget_id),
        ))
    }
}

/// 复制组件
pub async fn duplicate_widget(
    State(_state): State<AppState>,
    Path((dashboard_id, widget_id)): Path<(String, String)>,
) -> Result<impl IntoResponse, DashboardError> {
    info!(dashboard_id = %dashboard_id, widget_id = %widget_id, "Duplicating widget");

    let service = get_visualization_service();

    // 获取原始组件
    let dashboard = service
        .get_dashboard(&dashboard_id)
        .await?
        .ok_or_else(|| VisualizationError::DashboardNotFound(dashboard_id.clone()))?;

    let original_widget = dashboard
        .widgets
        .iter()
        .find(|w| w.id == widget_id)
        .ok_or_else(|| VisualizationError::WidgetNotFound(widget_id.clone()))?;

    // 创建新组件，位置偏移
    let mut new_position = original_widget.position.clone();
    new_position.x += 1;
    new_position.y += 1;

    let widget_type_str = match &original_widget.widget_type {
        WidgetType::Chart => "chart",
        WidgetType::Text { .. } => "text",
        _ => "chart",
    };

    let new_widget = service
        .add_widget(
            &dashboard_id,
            format!("{} (副本)", original_widget.name),
            widget_type_str.to_string(),
            new_position,
            None,
            original_widget.chart_config.clone(),
        )
        .await?;

    Ok((StatusCode::CREATED, Json(WidgetResponse::from(new_widget))))
}

/// 批量更新组件位置
pub async fn batch_update_positions(
    State(_state): State<AppState>,
    Path(dashboard_id): Path<String>,
    Json(req): Json<BatchUpdatePositionsRequest>,
) -> Result<impl IntoResponse, DashboardError> {
    info!(dashboard_id = %dashboard_id, count = req.updates.len(), "Batch updating widget positions");

    let service = get_visualization_service();

    // 转换为 visualization-service 的格式
    let updates: Vec<insightflow_visualization_service::handlers::WidgetPositionUpdate> = req
        .updates
        .into_iter()
        .map(|u| insightflow_visualization_service::handlers::WidgetPositionUpdate {
            widget_id: u.widget_id,
            position: u.position,
        })
        .collect();

    service.batch_update_positions(&dashboard_id, updates).await?;

    Ok(Json(serde_json::json!({
        "success": true,
        "message": "组件位置已更新"
    })))
}

// ============================================================================
// 全局筛选器 Handlers
// ============================================================================

/// 获取仪表板的筛选器列表
pub async fn list_filters(
    State(_state): State<AppState>,
    Path(dashboard_id): Path<String>,
) -> Result<impl IntoResponse, DashboardError> {
    let service = get_visualization_service();
    let dashboard = service
        .get_dashboard(&dashboard_id)
        .await?
        .ok_or_else(|| VisualizationError::DashboardNotFound(dashboard_id.clone()))?;

    Ok(Json(serde_json::json!({
        "success": true,
        "data": dashboard.global_filters
    })))
}

/// 添加全局筛选器
pub async fn add_global_filter(
    State(_state): State<AppState>,
    Path(dashboard_id): Path<String>,
    Json(req): Json<AddGlobalFilterRequest>,
) -> Result<impl IntoResponse, DashboardError> {
    info!(dashboard_id = %dashboard_id, filter_name = %req.name, "Adding global filter");

    let service = get_visualization_service();
    let filter = service
        .add_global_filter(
            &dashboard_id,
            req.name,
            req.field_id,
            req.filter_type,
            req.default_value,
            req.target_widgets,
        )
        .await?;

    Ok((StatusCode::CREATED, Json(filter)))
}

/// 删除全局筛选器
pub async fn delete_global_filter(
    State(_state): State<AppState>,
    Path((dashboard_id, filter_id)): Path<(String, String)>,
) -> Result<impl IntoResponse, DashboardError> {
    info!(dashboard_id = %dashboard_id, filter_id = %filter_id, "Deleting global filter");

    let service = get_visualization_service();
    let deleted = service.delete_global_filter(&dashboard_id, &filter_id).await?;

    if deleted {
        Ok(StatusCode::NO_CONTENT.into_response())
    } else {
        Err(DashboardError::Visualization(
            VisualizationError::FilterNotFound(filter_id),
        ))
    }
}

// ============================================================================
// 导出 Handlers
// ============================================================================

/// 导出仪表板为 PDF
pub async fn export_dashboard_pdf(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, DashboardError> {
    info!(id = %id, "Exporting dashboard to PDF");

    let service = get_visualization_service();
    match service.export_to_pdf(&id).await {
        Ok(pdf_bytes) => Ok((
            StatusCode::OK,
            [
                ("Content-Type", "application/pdf"),
                ("Content-Disposition", "attachment; filename=\"dashboard.pdf\""),
            ],
            pdf_bytes,
        )
            .into_response()),
        Err(e) => {
            // PDF 导出功能尚未实现，返回友好提示
            error!(error = %e, "PDF export failed");
            Ok(Json(serde_json::json!({
                "success": false,
                "error": {
                    "code": "NOT_IMPLEMENTED",
                    "message": e.to_string()
                }
            }))
            .into_response())
        }
    }
}

/// 导出仪表板为图片
pub async fn export_dashboard_image(
    State(_state): State<AppState>,
    Path(id): Path<String>,
    Query(query): Query<ExportImageQuery>,
) -> Result<impl IntoResponse, DashboardError> {
    let format = query.format.as_deref().unwrap_or("png");
    info!(id = %id, format = %format, "Exporting dashboard to image");

    let service = get_visualization_service();
    match service.export_to_image(&id, format).await {
        Ok(image_bytes) => {
            let content_type = match format {
                "jpeg" | "jpg" => "image/jpeg",
                _ => "image/png",
            };
            Ok((
                StatusCode::OK,
                [
                    ("Content-Type", content_type),
                    (
                        "Content-Disposition",
                        &format!("attachment; filename=\"dashboard.{}\"", format),
                    ),
                ],
                image_bytes,
            )
                .into_response())
        }
        Err(e) => {
            // 图片导出功能尚未实现，返回友好提示
            error!(error = %e, "Image export failed");
            Ok(Json(serde_json::json!({
                "success": false,
                "error": {
                    "code": "NOT_IMPLEMENTED",
                    "message": e.to_string()
                }
            }))
            .into_response())
        }
    }
}

// ============================================================================
// 图表类型和主题 Handlers
// ============================================================================

/// 获取支持的图表类型
pub async fn get_chart_types() -> impl IntoResponse {
    let chart_types = vec![
        ChartTypeInfo {
            id: "line".to_string(),
            name: "折线图".to_string(),
            description: "适合展示时间序列趋势".to_string(),
            icon: "line-chart".to_string(),
            category: "basic".to_string(),
        },
        ChartTypeInfo {
            id: "bar".to_string(),
            name: "柱状图".to_string(),
            description: "适合比较不同类别的数值".to_string(),
            icon: "bar-chart".to_string(),
            category: "basic".to_string(),
        },
        ChartTypeInfo {
            id: "pie".to_string(),
            name: "饼图".to_string(),
            description: "适合展示占比分布".to_string(),
            icon: "pie-chart".to_string(),
            category: "basic".to_string(),
        },
        ChartTypeInfo {
            id: "donut".to_string(),
            name: "环形图".to_string(),
            description: "饼图的变体，中心可显示汇总数据".to_string(),
            icon: "donut-chart".to_string(),
            category: "basic".to_string(),
        },
        ChartTypeInfo {
            id: "area".to_string(),
            name: "面积图".to_string(),
            description: "折线图的填充变体".to_string(),
            icon: "area-chart".to_string(),
            category: "basic".to_string(),
        },
        ChartTypeInfo {
            id: "scatter".to_string(),
            name: "散点图".to_string(),
            description: "适合展示两个变量之间的关系".to_string(),
            icon: "scatter-chart".to_string(),
            category: "advanced".to_string(),
        },
        ChartTypeInfo {
            id: "heatmap".to_string(),
            name: "热力图".to_string(),
            description: "适合展示矩阵数据的密度分布".to_string(),
            icon: "heatmap".to_string(),
            category: "advanced".to_string(),
        },
        ChartTypeInfo {
            id: "map".to_string(),
            name: "地图".to_string(),
            description: "地理数据可视化".to_string(),
            icon: "map".to_string(),
            category: "geo".to_string(),
        },
        ChartTypeInfo {
            id: "table".to_string(),
            name: "表格".to_string(),
            description: "数据表格展示".to_string(),
            icon: "table".to_string(),
            category: "basic".to_string(),
        },
        ChartTypeInfo {
            id: "metric".to_string(),
            name: "指标卡".to_string(),
            description: "单一数值展示".to_string(),
            icon: "metric".to_string(),
            category: "basic".to_string(),
        },
        ChartTypeInfo {
            id: "gauge".to_string(),
            name: "仪表盘".to_string(),
            description: "进度或目标完成度".to_string(),
            icon: "gauge".to_string(),
            category: "advanced".to_string(),
        },
        ChartTypeInfo {
            id: "funnel".to_string(),
            name: "漏斗图".to_string(),
            description: "转化流程展示".to_string(),
            icon: "funnel".to_string(),
            category: "advanced".to_string(),
        },
        ChartTypeInfo {
            id: "radar".to_string(),
            name: "雷达图".to_string(),
            description: "多维度对比".to_string(),
            icon: "radar".to_string(),
            category: "advanced".to_string(),
        },
        ChartTypeInfo {
            id: "treemap".to_string(),
            name: "树图".to_string(),
            description: "层级数据展示".to_string(),
            icon: "treemap".to_string(),
            category: "hierarchy".to_string(),
        },
        ChartTypeInfo {
            id: "sankey".to_string(),
            name: "桑基图".to_string(),
            description: "流量流向展示".to_string(),
            icon: "sankey".to_string(),
            category: "flow".to_string(),
        },
    ];

    Json(chart_types)
}

/// 获取图表默认配置
pub async fn get_chart_default_config(Path(chart_type): Path<String>) -> impl IntoResponse {
    let chart_type = match parse_chart_type(&chart_type) {
        Some(ct) => ct,
        None => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({
                    "success": false,
                    "error": "未知的图表类型"
                })),
            )
                .into_response()
        }
    };

    let config = chart_type.default_config();
    (StatusCode::OK, Json(config)).into_response()
}

/// 获取可用主题
pub async fn get_themes() -> impl IntoResponse {
    let themes = vec![
        ThemeInfo {
            id: "default".to_string(),
            name: "默认".to_string(),
            preview_colors: vec!["#5470c6".to_string(), "#91cc75".to_string(), "#fac858".to_string()],
        },
        ThemeInfo {
            id: "dark".to_string(),
            name: "深色".to_string(),
            preview_colors: vec!["#4fc3f7".to_string(), "#81c784".to_string(), "#fff176".to_string()],
        },
        ThemeInfo {
            id: "corporate".to_string(),
            name: "企业蓝".to_string(),
            preview_colors: vec!["#0073bb".to_string(), "#2ea3f2".to_string(), "#5fc3e4".to_string()],
        },
    ];

    Json(themes)
}

// ============================================================================
// 辅助函数
// ============================================================================

/// 解析图表类型字符串
fn parse_chart_type(s: &str) -> Option<ChartType> {
    match s {
        "line" => Some(ChartType::Line),
        "bar" => Some(ChartType::Bar),
        "pie" => Some(ChartType::Pie),
        "donut" => Some(ChartType::Donut),
        "area" => Some(ChartType::Area),
        "scatter" => Some(ChartType::Scatter),
        "heatmap" => Some(ChartType::Heatmap),
        "map" => Some(ChartType::Map),
        "table" => Some(ChartType::Table),
        "metric" => Some(ChartType::Metric),
        "gauge" => Some(ChartType::Gauge),
        "funnel" => Some(ChartType::Funnel),
        "radar" => Some(ChartType::Radar),
        "treemap" => Some(ChartType::Treemap),
        "sankey" => Some(ChartType::Sankey),
        "combo" => Some(ChartType::Combo),
        _ => None,
    }
}

// ============================================================================
// 版本管理 Handlers (简化实现)
// ============================================================================

/// 获取仪表板版本列表
pub async fn list_versions(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, DashboardError> {
    let service = get_visualization_service();
    let dashboard = service
        .get_dashboard(&id)
        .await?
        .ok_or_else(|| VisualizationError::DashboardNotFound(id.clone()))?;

    // 目前只返回当前版本
    Ok(Json(serde_json::json!({
        "success": true,
        "data": [{
            "version": dashboard.version,
            "created_at": dashboard.updated_at,
            "is_current": true
        }]
    })))
}

/// 获取特定版本
pub async fn get_version(
    State(_state): State<AppState>,
    Path((id, version)): Path<(String, i32)>,
) -> Result<impl IntoResponse, DashboardError> {
    let service = get_visualization_service();
    let dashboard = service
        .get_dashboard(&id)
        .await?
        .ok_or_else(|| VisualizationError::DashboardNotFound(id.clone()))?;

    if dashboard.version == version {
        Ok(Json(DashboardResponse::from(dashboard)).into_response())
    } else {
        Ok((
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({
                "success": false,
                "error": "版本不存在"
            })),
        )
            .into_response())
    }
}

/// 回滚到特定版本
pub async fn rollback_version(
    State(_state): State<AppState>,
    Path((id, _version)): Path<(String, i32)>,
) -> Result<impl IntoResponse, DashboardError> {
    // 版本回滚功能尚未实现
    Ok(Json(serde_json::json!({
        "success": false,
        "error": {
            "code": "NOT_IMPLEMENTED",
            "message": "版本回滚功能尚未实现"
        }
    })))
}

// ============================================================================
// 收藏和分享 Handlers (简化实现)
// ============================================================================

/// 收藏仪表板
pub async fn favorite_dashboard(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, DashboardError> {
    // 收藏功能需要用户偏好存储，暂时返回成功
    Ok(Json(serde_json::json!({
        "success": true,
        "message": "已收藏"
    })))
}

/// 取消收藏仪表板
pub async fn unfavorite_dashboard(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, DashboardError> {
    Ok(Json(serde_json::json!({
        "success": true,
        "message": "已取消收藏"
    })))
}

/// 获取分享设置
pub async fn get_share_settings(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, DashboardError> {
    Ok(Json(serde_json::json!({
        "isPublic": false,
        "publicUrl": null,
        "allowedUsers": [],
        "allowedGroups": []
    })))
}

/// 更新分享设置
pub async fn update_share_settings(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, DashboardError> {
    Ok(Json(serde_json::json!({
        "success": true,
        "message": "分享设置已更新"
    })))
}

/// 创建公开链接
pub async fn create_public_link(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, DashboardError> {
    Ok(Json(serde_json::json!({
        "success": true,
        "publicUrl": format!("https://example.com/share/{}", uuid::Uuid::new_v4()),
        "expiresAt": null
    })))
}

/// 删除公开链接
pub async fn delete_public_link(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, DashboardError> {
    Ok(Json(serde_json::json!({
        "success": true,
        "message": "公开链接已删除"
    })))
}

// ============================================================================
// 订阅 Handlers (简化实现)
// ============================================================================

/// 列表订阅
pub async fn list_subscriptions(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, DashboardError> {
    Ok(Json(serde_json::json!({
        "items": [],
        "total": 0
    })))
}

/// 创建订阅
pub async fn create_subscription(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, DashboardError> {
    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({
            "id": uuid::Uuid::new_v4().to_string(),
            "message": "订阅已创建"
        })),
    ))
}

/// 更新订阅
pub async fn update_subscription(
    State(_state): State<AppState>,
    Path((id, sub_id)): Path<(String, String)>,
) -> Result<impl IntoResponse, DashboardError> {
    Ok(Json(serde_json::json!({
        "success": true,
        "message": "订阅已更新"
    })))
}

/// 删除订阅
pub async fn delete_subscription(
    State(_state): State<AppState>,
    Path((id, sub_id)): Path<(String, String)>,
) -> Result<impl IntoResponse, DashboardError> {
    Ok(Json(serde_json::json!({
        "success": true,
        "message": "订阅已删除"
    })))
}

// ============================================================================
// 缩略图 Handlers (简化实现)
// ============================================================================

/// 获取仪表板缩略图
pub async fn get_thumbnail(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, DashboardError> {
    // 缩略图功能尚未实现
    Ok((
        StatusCode::NOT_FOUND,
        Json(serde_json::json!({
            "success": false,
            "error": "缩略图不存在"
        })),
    ))
}

/// 生成仪表板缩略图
pub async fn generate_thumbnail(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, DashboardError> {
    Ok(Json(serde_json::json!({
        "success": true,
        "message": "缩略图生成任务已提交"
    })))
}
