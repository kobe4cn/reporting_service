//! HTTP 请求处理器
//!
//! 处理仪表板和图表的 CRUD 操作

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::charts::{ChartConfig, ChartType};
use crate::dashboards::{
    Dashboard, DashboardLayout, DashboardSettings, DashboardTheme, GlobalFilter, Widget,
    WidgetPosition,
};
use crate::services::VisualizationService;

/// 应用状态
pub struct AppState {
    pub service: Arc<VisualizationService>,
}

// ============================================================================
// 仪表板 Handlers
// ============================================================================

/// 创建仪表板请求
#[derive(Debug, Deserialize)]
pub struct CreateDashboardRequest {
    pub name: String,
    pub description: Option<String>,
    pub folder_id: Option<String>,
}

/// 创建仪表板
pub async fn create_dashboard(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateDashboardRequest>,
) -> impl IntoResponse {
    let tenant_id = "default_tenant".to_string(); // TODO: 从认证上下文获取
    let user_id = "default_user".to_string();

    match state
        .service
        .create_dashboard(req.name, req.description, req.folder_id, tenant_id, user_id)
        .await
    {
        Ok(dashboard) => (
            StatusCode::CREATED,
            Json(DashboardResponse::from(dashboard)),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

/// 获取仪表板
pub async fn get_dashboard(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.get_dashboard(&id).await {
        Ok(Some(dashboard)) => {
            (StatusCode::OK, Json(DashboardResponse::from(dashboard))).into_response()
        }
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                error: "仪表板不存在".to_string(),
            }),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

/// 仪表板列表查询参数
#[derive(Debug, Deserialize)]
pub struct ListDashboardsQuery {
    pub folder_id: Option<String>,
    pub search: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

/// 获取仪表板列表
pub async fn list_dashboards(
    State(state): State<Arc<AppState>>,
    Query(query): Query<ListDashboardsQuery>,
) -> impl IntoResponse {
    let tenant_id = "default_tenant".to_string();
    let page = query.page.unwrap_or(1);
    let page_size = query.page_size.unwrap_or(20);

    match state
        .service
        .list_dashboards(
            &tenant_id,
            query.folder_id.as_deref(),
            query.search.as_deref(),
            page,
            page_size,
        )
        .await
    {
        Ok((dashboards, total)) => {
            let response = ListDashboardsResponse {
                dashboards: dashboards.into_iter().map(DashboardSummary::from).collect(),
                total,
                page,
                page_size,
            };
            (StatusCode::OK, Json(response)).into_response()
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

/// 更新仪表板请求
#[derive(Debug, Deserialize)]
pub struct UpdateDashboardRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub folder_id: Option<String>,
    pub layout: Option<DashboardLayout>,
    pub theme: Option<DashboardTheme>,
    pub settings: Option<DashboardSettings>,
}

/// 更新仪表板
pub async fn update_dashboard(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(req): Json<UpdateDashboardRequest>,
) -> impl IntoResponse {
    match state
        .service
        .update_dashboard(
            &id,
            req.name,
            req.description,
            req.folder_id,
            req.layout,
            req.theme,
            req.settings,
        )
        .await
    {
        Ok(dashboard) => (StatusCode::OK, Json(DashboardResponse::from(dashboard))).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

/// 删除仪表板
pub async fn delete_dashboard(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.delete_dashboard(&id).await {
        Ok(true) => StatusCode::NO_CONTENT.into_response(),
        Ok(false) => (
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                error: "仪表板不存在".to_string(),
            }),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

/// 复制仪表板
pub async fn duplicate_dashboard(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let user_id = "default_user".to_string();

    match state.service.duplicate_dashboard(&id, &user_id).await {
        Ok(dashboard) => (
            StatusCode::CREATED,
            Json(DashboardResponse::from(dashboard)),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

/// 发布仪表板
pub async fn publish_dashboard(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.publish_dashboard(&id).await {
        Ok(dashboard) => (StatusCode::OK, Json(DashboardResponse::from(dashboard))).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

// ============================================================================
// 组件 Handlers
// ============================================================================

/// 添加组件请求
#[derive(Debug, Deserialize)]
pub struct AddWidgetRequest {
    pub name: String,
    pub widget_type: String,
    pub position: WidgetPosition,
    pub chart_type: Option<ChartType>,
    pub data_config: Option<WidgetDataConfigRequest>,
    pub chart_config: Option<ChartConfig>,
}

/// 组件数据配置请求
#[derive(Debug, Deserialize)]
pub struct WidgetDataConfigRequest {
    pub dataset_id: String,
    pub dimensions: Vec<FieldMappingRequest>,
    pub measures: Vec<FieldMappingRequest>,
}

/// 字段映射请求
#[derive(Debug, Deserialize)]
pub struct FieldMappingRequest {
    pub field_id: String,
    pub alias: Option<String>,
    pub aggregation: Option<String>,
}

/// 添加组件
pub async fn add_widget(
    State(state): State<Arc<AppState>>,
    Path(dashboard_id): Path<String>,
    Json(req): Json<AddWidgetRequest>,
) -> impl IntoResponse {
    match state
        .service
        .add_widget(
            &dashboard_id,
            req.name,
            req.widget_type,
            req.position,
            req.chart_type,
            req.chart_config,
        )
        .await
    {
        Ok(widget) => (StatusCode::CREATED, Json(WidgetResponse::from(widget))).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

/// 更新组件请求
#[derive(Debug, Deserialize)]
pub struct UpdateWidgetRequest {
    pub name: Option<String>,
    pub position: Option<WidgetPosition>,
    pub chart_config: Option<ChartConfig>,
}

/// 更新组件
pub async fn update_widget(
    State(state): State<Arc<AppState>>,
    Path((dashboard_id, widget_id)): Path<(String, String)>,
    Json(req): Json<UpdateWidgetRequest>,
) -> impl IntoResponse {
    match state
        .service
        .update_widget(
            &dashboard_id,
            &widget_id,
            req.name,
            req.position,
            req.chart_config,
        )
        .await
    {
        Ok(widget) => (StatusCode::OK, Json(WidgetResponse::from(widget))).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

/// 删除组件
pub async fn delete_widget(
    State(state): State<Arc<AppState>>,
    Path((dashboard_id, widget_id)): Path<(String, String)>,
) -> impl IntoResponse {
    match state.service.delete_widget(&dashboard_id, &widget_id).await {
        Ok(true) => StatusCode::NO_CONTENT.into_response(),
        Ok(false) => (
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                error: "组件不存在".to_string(),
            }),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

/// 批量更新组件位置请求
#[derive(Debug, Deserialize)]
pub struct BatchUpdatePositionsRequest {
    pub updates: Vec<WidgetPositionUpdate>,
}

/// 组件位置更新
#[derive(Debug, Deserialize)]
pub struct WidgetPositionUpdate {
    pub widget_id: String,
    pub position: WidgetPosition,
}

/// 批量更新组件位置
pub async fn batch_update_positions(
    State(state): State<Arc<AppState>>,
    Path(dashboard_id): Path<String>,
    Json(req): Json<BatchUpdatePositionsRequest>,
) -> impl IntoResponse {
    match state
        .service
        .batch_update_positions(&dashboard_id, req.updates)
        .await
    {
        Ok(_) => StatusCode::OK.into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

// ============================================================================
// 全局筛选器 Handlers
// ============================================================================

/// 添加全局筛选器请求
#[derive(Debug, Deserialize)]
pub struct AddGlobalFilterRequest {
    pub name: String,
    pub field_id: String,
    pub filter_type: String,
    pub default_value: Option<serde_json::Value>,
    pub target_widgets: Vec<String>,
}

/// 添加全局筛选器
pub async fn add_global_filter(
    State(state): State<Arc<AppState>>,
    Path(dashboard_id): Path<String>,
    Json(req): Json<AddGlobalFilterRequest>,
) -> impl IntoResponse {
    match state
        .service
        .add_global_filter(
            &dashboard_id,
            req.name,
            req.field_id,
            req.filter_type,
            req.default_value,
            req.target_widgets,
        )
        .await
    {
        Ok(filter) => (StatusCode::CREATED, Json(filter)).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

/// 删除全局筛选器
pub async fn delete_global_filter(
    State(state): State<Arc<AppState>>,
    Path((dashboard_id, filter_id)): Path<(String, String)>,
) -> impl IntoResponse {
    match state
        .service
        .delete_global_filter(&dashboard_id, &filter_id)
        .await
    {
        Ok(true) => StatusCode::NO_CONTENT.into_response(),
        Ok(false) => (
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                error: "筛选器不存在".to_string(),
            }),
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

// ============================================================================
// 图表类型 Handlers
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

    (StatusCode::OK, Json(chart_types))
}

/// 获取图表默认配置
pub async fn get_chart_default_config(Path(chart_type): Path<String>) -> impl IntoResponse {
    let chart_type = match chart_type.as_str() {
        "line" => ChartType::Line,
        "bar" => ChartType::Bar,
        "pie" => ChartType::Pie,
        "donut" => ChartType::Donut,
        "area" => ChartType::Area,
        "scatter" => ChartType::Scatter,
        "heatmap" => ChartType::Heatmap,
        "map" => ChartType::Map,
        "table" => ChartType::Table,
        "metric" => ChartType::Metric,
        "gauge" => ChartType::Gauge,
        "funnel" => ChartType::Funnel,
        "radar" => ChartType::Radar,
        "treemap" => ChartType::Treemap,
        "sankey" => ChartType::Sankey,
        "combo" => ChartType::Combo,
        _ => {
            return (
                StatusCode::NOT_FOUND,
                Json(ErrorResponse {
                    error: "未知的图表类型".to_string(),
                }),
            )
                .into_response();
        }
    };

    let config = chart_type.default_config();
    (StatusCode::OK, Json(config)).into_response()
}

// ============================================================================
// 主题 Handlers
// ============================================================================

/// 获取可用主题
pub async fn get_themes() -> impl IntoResponse {
    let themes = vec![
        ThemeInfo {
            id: "default".to_string(),
            name: "默认".to_string(),
            preview_colors: vec![
                "#5470c6".to_string(),
                "#91cc75".to_string(),
                "#fac858".to_string(),
            ],
        },
        ThemeInfo {
            id: "dark".to_string(),
            name: "深色".to_string(),
            preview_colors: vec![
                "#4fc3f7".to_string(),
                "#81c784".to_string(),
                "#fff176".to_string(),
            ],
        },
        ThemeInfo {
            id: "corporate".to_string(),
            name: "企业蓝".to_string(),
            preview_colors: vec![
                "#0073bb".to_string(),
                "#2ea3f2".to_string(),
                "#5fc3e4".to_string(),
            ],
        },
    ];

    (StatusCode::OK, Json(themes))
}

// ============================================================================
// 导出 Handlers
// ============================================================================

/// 导出仪表板为 PDF
pub async fn export_dashboard_pdf(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.export_to_pdf(&id).await {
        Ok(pdf_bytes) => (
            StatusCode::OK,
            [
                ("Content-Type", "application/pdf"),
                (
                    "Content-Disposition",
                    "attachment; filename=\"dashboard.pdf\"",
                ),
            ],
            pdf_bytes,
        )
            .into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

/// 导出仪表板为图片
pub async fn export_dashboard_image(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Query(query): Query<ExportImageQuery>,
) -> impl IntoResponse {
    let format = query.format.as_deref().unwrap_or("png");

    match state.service.export_to_image(&id, format).await {
        Ok(image_bytes) => {
            let content_type = match format {
                "jpeg" | "jpg" => "image/jpeg",
                _ => "image/png",
            };
            (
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
                .into_response()
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: e.to_string(),
            }),
        )
            .into_response(),
    }
}

/// 导出图片查询参数
#[derive(Debug, Deserialize)]
pub struct ExportImageQuery {
    pub format: Option<String>,
}

// ============================================================================
// Response DTOs
// ============================================================================

/// 错误响应
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
}

/// 仪表板响应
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

/// 仪表板摘要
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

/// 仪表板列表响应
#[derive(Debug, Serialize)]
pub struct ListDashboardsResponse {
    pub dashboards: Vec<DashboardSummary>,
    pub total: u64,
    pub page: u32,
    pub page_size: u32,
}

/// 组件响应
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
            crate::dashboards::WidgetType::Chart => "chart".to_string(),
            crate::dashboards::WidgetType::Text { .. } => "text".to_string(),
            crate::dashboards::WidgetType::Filter { .. } => "filter".to_string(),
            crate::dashboards::WidgetType::Image { .. } => "image".to_string(),
            crate::dashboards::WidgetType::Embed { .. } => "embed".to_string(),
            crate::dashboards::WidgetType::Container { .. } => "container".to_string(),
            crate::dashboards::WidgetType::Tabs { .. } => "tabs".to_string(),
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

/// 图表类型信息
#[derive(Debug, Serialize)]
pub struct ChartTypeInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub icon: String,
    pub category: String,
}

/// 主题信息
#[derive(Debug, Serialize)]
pub struct ThemeInfo {
    pub id: String,
    pub name: String,
    pub preview_colors: Vec<String>,
}

// ============================================================================
// Router
// ============================================================================

use axum::{
    Router,
    routing::{delete, get, post, put},
};

/// 创建可视化服务路由
pub fn create_router(state: Arc<AppState>) -> Router {
    Router::new()
        // 仪表板路由
        .route("/dashboards", post(create_dashboard))
        .route("/dashboards", get(list_dashboards))
        .route("/dashboards/{id}", get(get_dashboard))
        .route("/dashboards/{id}", put(update_dashboard))
        .route("/dashboards/{id}", delete(delete_dashboard))
        .route("/dashboards/{id}/duplicate", post(duplicate_dashboard))
        .route("/dashboards/{id}/publish", post(publish_dashboard))
        .route("/dashboards/{id}/export/pdf", get(export_dashboard_pdf))
        .route("/dashboards/{id}/export/image", get(export_dashboard_image))
        // 组件路由
        .route("/dashboards/{dashboard_id}/widgets", post(add_widget))
        .route(
            "/dashboards/{dashboard_id}/widgets/{widget_id}",
            put(update_widget),
        )
        .route(
            "/dashboards/{dashboard_id}/widgets/{widget_id}",
            delete(delete_widget),
        )
        .route(
            "/dashboards/{dashboard_id}/widgets/positions",
            put(batch_update_positions),
        )
        // 全局筛选器路由
        .route(
            "/dashboards/{dashboard_id}/filters",
            post(add_global_filter),
        )
        .route(
            "/dashboards/{dashboard_id}/filters/{filter_id}",
            delete(delete_global_filter),
        )
        // 图表类型路由
        .route("/chart-types", get(get_chart_types))
        .route(
            "/chart-types/:chart_type/config",
            get(get_chart_default_config),
        )
        // 主题路由
        .route("/themes", get(get_themes))
        .with_state(state)
}
