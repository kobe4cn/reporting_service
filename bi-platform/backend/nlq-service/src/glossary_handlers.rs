//! 业务术语库 API 处理器
//!
//! 提供术语的 CRUD、搜索、批量导入导出等 API

use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use insightflow_common::error::AppError;
use crate::glossary::*;
use crate::handlers::{AppState, ApiAppError};

/// 创建术语
pub async fn create_term(
    State(_state): State<Arc<AppState>>,
    Json(req): Json<CreateTermRequest>,
) -> Result<Json<ApiResponse<BusinessTerm>>, ApiAppError> {
    // TODO: 从请求上下文获取 tenant_id 和 user_id
    let tenant_id = "demo-tenant";
    let user_id = "demo-user";

    let service = GlossaryService::new();
    service.validate_term(&req)?;

    let term = service.create_term(tenant_id, user_id, req)?;

    Ok(Json(ApiResponse::success(term)))
}

/// 获取术语列表
pub async fn list_terms(
    State(_state): State<Arc<AppState>>,
    Query(params): Query<ListTermsQuery>,
) -> Result<Json<ApiResponse<TermResponse>>, ApiAppError> {
    let service = GlossaryService::new();

    let request = TermSearchRequest {
        keyword: params.keyword,
        term_type: params.term_type,
        tags: params.tags,
        is_active: Some(true),
        include_inactive: params.include_inactive.unwrap_or(false),
    };

    let response = service.search_terms(
        "demo-tenant",
        request,
        params.page.unwrap_or(1),
        params.page_size.unwrap_or(20),
    )?;

    Ok(Json(ApiResponse::success(response)))
}

/// 获取单个术语
pub async fn get_term(
    State(_state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<BusinessTerm>>, ApiAppError> {
    // TODO: 从数据库获取术语
    Err(ApiAppError::from(AppError::NotFound {
        resource_type: "术语".to_string(),
        resource_id: id,
    }))
}

/// 更新术语
pub async fn update_term(
    State(_state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(req): Json<UpdateTermRequest>,
) -> Result<Json<ApiResponse<BusinessTerm>>, ApiAppError> {
    let service = GlossaryService::new();

    let term = service.update_term("demo-tenant", &id, req)?;

    Ok(Json(ApiResponse::success(term)))
}

/// 删除术语
pub async fn delete_term(
    State(_state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<bool>>, ApiAppError> {
    let service = GlossaryService::new();
    service.delete_term("demo-tenant", &id)?;

    Ok(Json(ApiResponse::success(true)))
}

/// 批量导入术语
pub async fn bulk_import_terms(
    State(_state): State<Arc<AppState>>,
    Json(req): Json<BulkImportRequest>,
) -> Result<Json<ApiResponse<BulkImportResult>>, ApiAppError> {
    let service = GlossaryService::new();
    let result = service.bulk_import("demo-tenant", "demo-user", req)?;

    Ok(Json(ApiResponse::success(result)))
}

/// 导出术语为 CSV
pub async fn export_terms(
    State(_state): State<Arc<AppState>>,
    Query(params): Query<ExportTermsQuery>,
) -> Result<String, ApiAppError> {
    let service = GlossaryService::new();

    let csv = service.export_terms("demo-tenant", params.term_type)?;

    Ok(csv)
}

/// 获取术语统计
pub async fn get_glossary_stats(
    State(_state): State<Arc<AppState>>,
) -> Result<Json<ApiResponse<GlossaryStatistics>>, ApiAppError> {
    let service = GlossaryService::new();
    let stats = service.get_statistics("demo-tenant")?;

    Ok(Json(ApiResponse::success(stats)))
}

/// 搜索术语
pub async fn search_terms(
    State(_state): State<Arc<AppState>>,
    Json(req): Json<TermSearchRequest>,
) -> Result<Json<ApiResponse<TermResponse>>, ApiAppError> {
    let service = GlossaryService::new();

    let response = service.search_terms(
        "demo-tenant",
        req,
        1,
        20,
    )?;

    Ok(Json(ApiResponse::success(response)))
}

/// 查询参数
#[derive(Debug, Deserialize)]
pub struct ListTermsQuery {
    pub keyword: Option<String>,
    pub term_type: Option<TermType>,
    pub tags: Option<Vec<String>>,
    pub page: Option<usize>,
    pub page_size: Option<usize>,
    pub include_inactive: Option<bool>,
}

/// 导出参数
#[derive(Debug, Deserialize)]
pub struct ExportTermsQuery {
    pub term_type: Option<TermType>,
}

/// API 响应包装器
#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T> ApiResponse<T> {
    fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    fn error(error: String) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(error),
        }
    }
}
