//! 数据传输对象与请求/响应模型
//!
//! 定义 API 层的数据结构

use serde::{Deserialize, Serialize};

/// API 响应包装
#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<ApiError>,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    pub fn error(error: ApiError) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(error),
        }
    }
}

/// API 错误
#[derive(Debug, Serialize)]
pub struct ApiError {
    pub code: String,
    pub message: String,
    pub details: Option<serde_json::Value>,
}

impl ApiError {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            details: None,
        }
    }

    pub fn with_details(mut self, details: serde_json::Value) -> Self {
        self.details = Some(details);
        self
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new("NOT_FOUND", message)
    }

    pub fn validation_error(message: impl Into<String>) -> Self {
        Self::new("VALIDATION_ERROR", message)
    }

    pub fn internal_error(message: impl Into<String>) -> Self {
        Self::new("INTERNAL_ERROR", message)
    }

    pub fn unauthorized(message: impl Into<String>) -> Self {
        Self::new("UNAUTHORIZED", message)
    }

    pub fn forbidden(message: impl Into<String>) -> Self {
        Self::new("FORBIDDEN", message)
    }
}

/// 分页请求
#[derive(Debug, Deserialize)]
pub struct PaginationRequest {
    #[serde(default = "default_page")]
    pub page: u32,
    #[serde(default = "default_page_size")]
    pub page_size: u32,
}

fn default_page() -> u32 {
    1
}

fn default_page_size() -> u32 {
    20
}

impl Default for PaginationRequest {
    fn default() -> Self {
        Self {
            page: 1,
            page_size: 20,
        }
    }
}

/// 分页响应
#[derive(Debug, Serialize)]
pub struct PaginatedResponse<T> {
    pub items: Vec<T>,
    pub total: u64,
    pub page: u32,
    pub page_size: u32,
    pub total_pages: u32,
}

impl<T> PaginatedResponse<T> {
    pub fn new(items: Vec<T>, total: u64, page: u32, page_size: u32) -> Self {
        let total_pages = if page_size > 0 {
            ((total as f64) / (page_size as f64)).ceil() as u32
        } else {
            0
        };

        Self {
            items,
            total,
            page,
            page_size,
            total_pages,
        }
    }
}

/// 排序请求
#[derive(Debug, Deserialize)]
pub struct SortRequest {
    pub field: String,
    #[serde(default)]
    pub direction: SortDirection,
}

/// 排序方向
#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SortDirection {
    #[default]
    Asc,
    Desc,
}

/// 批量操作请求
#[derive(Debug, Deserialize)]
pub struct BulkRequest<T> {
    pub items: Vec<T>,
}

/// 批量操作响应
#[derive(Debug, Serialize)]
pub struct BulkResponse<T> {
    pub successful: Vec<T>,
    pub failed: Vec<BulkFailure>,
}

/// 批量操作失败项
#[derive(Debug, Serialize)]
pub struct BulkFailure {
    pub index: usize,
    pub error: String,
}

/// ID 列表请求
#[derive(Debug, Deserialize)]
pub struct IdsRequest {
    pub ids: Vec<String>,
}

/// 导出选项
#[derive(Debug, Deserialize)]
pub struct ExportOptions {
    /// 导出格式
    pub format: ExportFormat,
    /// 是否包含数据
    #[serde(default = "bool_true")]
    pub include_data: bool,
    /// 是否包含配置
    #[serde(default = "bool_true")]
    pub include_config: bool,
    /// 图片质量 (用于图片导出)
    pub quality: Option<u8>,
    /// 纸张大小 (用于 PDF 导出)
    pub paper_size: Option<PaperSize>,
}

fn bool_true() -> bool {
    true
}

/// 导出格式
#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExportFormat {
    Pdf,
    Png,
    Jpeg,
    Svg,
    Excel,
    Csv,
    Json,
}

/// 纸张大小
#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PaperSize {
    A4,
    A3,
    Letter,
    Legal,
    Custom { width: f64, height: f64 },
}

/// 共享设置
#[derive(Debug, Deserialize, Serialize)]
pub struct ShareSettings {
    /// 是否公开
    pub is_public: bool,
    /// 共享链接
    pub share_link: Option<String>,
    /// 链接过期时间
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
    /// 访问密码
    pub password: Option<String>,
    /// 允许的域名
    pub allowed_domains: Option<Vec<String>>,
}

/// 权限设置
#[derive(Debug, Deserialize, Serialize)]
pub struct PermissionSettings {
    /// 所有者
    pub owner_id: String,
    /// 编辑者
    pub editors: Vec<String>,
    /// 查看者
    pub viewers: Vec<String>,
    /// 是否继承文件夹权限
    pub inherit_from_folder: bool,
}

/// 定时刷新设置
#[derive(Debug, Deserialize, Serialize)]
pub struct RefreshSettings {
    /// 是否启用
    pub enabled: bool,
    /// 刷新间隔（秒）
    pub interval_seconds: u32,
    /// 刷新时间范围
    pub active_hours: Option<ActiveHours>,
}

/// 活动时间范围
#[derive(Debug, Deserialize, Serialize)]
pub struct ActiveHours {
    pub start_hour: u8,
    pub end_hour: u8,
    pub timezone: String,
}

/// 嵌入配置
#[derive(Debug, Deserialize, Serialize)]
pub struct EmbedConfig {
    /// 嵌入 ID
    pub embed_id: String,
    /// 允许的来源
    pub allowed_origins: Vec<String>,
    /// 是否显示工具栏
    pub show_toolbar: bool,
    /// 是否允许筛选
    pub allow_filtering: bool,
    /// 是否允许下载
    pub allow_download: bool,
    /// 自定义 CSS
    pub custom_css: Option<String>,
}

/// 审计日志
#[derive(Debug, Serialize)]
pub struct AuditLog {
    pub id: String,
    pub dashboard_id: String,
    pub action: AuditAction,
    pub user_id: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub details: Option<serde_json::Value>,
}

/// 审计动作
#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditAction {
    Created,
    Updated,
    Deleted,
    Published,
    Unpublished,
    Shared,
    Viewed,
    Exported,
    Duplicated,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_api_response() {
        let response: ApiResponse<String> = ApiResponse::success("test".to_string());
        assert!(response.success);
        assert!(response.data.is_some());
        assert!(response.error.is_none());
    }

    #[test]
    fn test_paginated_response() {
        let response = PaginatedResponse::new(vec![1, 2, 3], 10, 1, 3);
        assert_eq!(response.total_pages, 4);
    }
}
