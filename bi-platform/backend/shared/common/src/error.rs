//! 统一错误处理框架
//!
//! 定义应用级别的错误类型，支持错误码、HTTP 状态码映射和结构化错误响应。

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// 应用统一错误类型
#[derive(Error, Debug)]
pub enum AppError {
    // 认证相关错误 (10xxxx)
    #[error("认证失败: {message}")]
    AuthenticationFailed { code: u32, message: String },

    #[error("Token 无效或已过期")]
    InvalidToken,

    #[error("权限不足: {resource}")]
    PermissionDenied { resource: String },

    // 租户相关错误 (20xxxx)
    #[error("租户不存在: {tenant_id}")]
    TenantNotFound { tenant_id: String },

    #[error("租户已禁用: {tenant_id}")]
    TenantDisabled { tenant_id: String },

    #[error("超出租户资源限额: {resource}")]
    TenantQuotaExceeded { resource: String },

    // 数据源相关错误 (30xxxx)
    #[error("数据源连接失败: {message}")]
    DataSourceConnectionFailed { code: u32, message: String },

    #[error("数据源不存在: {datasource_id}")]
    DataSourceNotFound { datasource_id: String },

    #[error("不支持的数据源类型: {datasource_type}")]
    UnsupportedDataSourceType { datasource_type: String },

    // 数据建模相关错误 (40xxxx)
    #[error("数据集不存在: {dataset_id}")]
    DatasetNotFound { dataset_id: String },

    #[error("表达式语法错误: {message}")]
    ExpressionSyntaxError { message: String, position: Option<usize> },

    #[error("字段不存在: {field_name}")]
    FieldNotFound { field_name: String },

    // 查询相关错误 (50xxxx)
    #[error("查询超时")]
    QueryTimeout,

    #[error("查询取消")]
    QueryCancelled,

    #[error("查询语法错误: {message}")]
    QuerySyntaxError { message: String },

    #[error("查询结果过大")]
    QueryResultTooLarge,

    // 可视化相关错误 (60xxxx)
    #[error("图表配置无效: {message}")]
    InvalidChartConfig { message: String },

    // 报表相关错误 (70xxxx)
    #[error("仪表板不存在: {dashboard_id}")]
    DashboardNotFound { dashboard_id: String },

    #[error("报表不存在: {report_id}")]
    ReportNotFound { report_id: String },

    // 通用错误
    #[error("参数验证失败: {message}")]
    ValidationError { message: String },

    #[error("资源不存在: {resource_type}/{resource_id}")]
    NotFound {
        resource_type: String,
        resource_id: String,
    },

    #[error("资源已存在: {resource_type}/{resource_id}")]
    AlreadyExists {
        resource_type: String,
        resource_id: String,
    },

    #[error("内部服务错误: {message}")]
    InternalError { message: String },

    #[error("外部服务调用失败: {service}")]
    ExternalServiceError { service: String, message: String },

    #[error("数据库错误: {0}")]
    DatabaseError(String),

    #[error("缓存错误: {0}")]
    CacheError(String),

    #[error("序列化错误: {0}")]
    SerializationError(String),
}

impl AppError {
    /// 获取错误码
    pub fn error_code(&self) -> u32 {
        match self {
            // 认证错误 10xxxx
            Self::AuthenticationFailed { code, .. } => *code,
            Self::InvalidToken => 101001,
            Self::PermissionDenied { .. } => 103001,

            // 租户错误 20xxxx
            Self::TenantNotFound { .. } => 202001,
            Self::TenantDisabled { .. } => 202002,
            Self::TenantQuotaExceeded { .. } => 202003,

            // 数据源错误 30xxxx
            Self::DataSourceConnectionFailed { code, .. } => *code,
            Self::DataSourceNotFound { .. } => 302001,
            Self::UnsupportedDataSourceType { .. } => 301001,

            // 数据建模错误 40xxxx
            Self::DatasetNotFound { .. } => 402001,
            Self::ExpressionSyntaxError { .. } => 401001,
            Self::FieldNotFound { .. } => 402002,

            // 查询错误 50xxxx
            Self::QueryTimeout => 504001,
            Self::QueryCancelled => 504002,
            Self::QuerySyntaxError { .. } => 501001,
            Self::QueryResultTooLarge => 502001,

            // 可视化错误 60xxxx
            Self::InvalidChartConfig { .. } => 601001,

            // 报表错误 70xxxx
            Self::DashboardNotFound { .. } => 702001,
            Self::ReportNotFound { .. } => 702002,

            // 通用错误
            Self::ValidationError { .. } => 900001,
            Self::NotFound { .. } => 900002,
            Self::AlreadyExists { .. } => 900003,
            Self::InternalError { .. } => 900004,
            Self::ExternalServiceError { .. } => 900005,
            Self::DatabaseError(_) => 900006,
            Self::CacheError(_) => 900007,
            Self::SerializationError(_) => 900008,
        }
    }

    /// 获取 HTTP 状态码
    pub fn http_status(&self) -> u16 {
        match self {
            Self::AuthenticationFailed { .. } | Self::InvalidToken => 401,
            Self::PermissionDenied { .. } => 403,
            Self::TenantNotFound { .. }
            | Self::DataSourceNotFound { .. }
            | Self::DatasetNotFound { .. }
            | Self::DashboardNotFound { .. }
            | Self::ReportNotFound { .. }
            | Self::NotFound { .. }
            | Self::FieldNotFound { .. } => 404,
            Self::AlreadyExists { .. } => 409,
            Self::ValidationError { .. }
            | Self::ExpressionSyntaxError { .. }
            | Self::QuerySyntaxError { .. }
            | Self::InvalidChartConfig { .. }
            | Self::UnsupportedDataSourceType { .. } => 400,
            Self::TenantDisabled { .. } => 403,
            Self::TenantQuotaExceeded { .. } => 429,
            Self::QueryTimeout | Self::QueryCancelled => 408,
            Self::QueryResultTooLarge => 413,
            Self::DataSourceConnectionFailed { .. } | Self::ExternalServiceError { .. } => 502,
            _ => 500,
        }
    }

    /// 判断是否为客户端错误
    pub fn is_client_error(&self) -> bool {
        let status = self.http_status();
        (400..500).contains(&status)
    }

    /// 判断是否为服务端错误
    pub fn is_server_error(&self) -> bool {
        let status = self.http_status();
        (500..600).contains(&status)
    }
}

/// 结构化错误响应
#[derive(Debug, Serialize, Deserialize)]
pub struct ErrorResponse {
    pub code: u32,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trace_id: Option<String>,
}

impl ErrorResponse {
    pub fn new(error: &AppError) -> Self {
        Self {
            code: error.error_code(),
            message: error.to_string(),
            details: None,
            trace_id: None,
        }
    }

    pub fn with_details(mut self, details: serde_json::Value) -> Self {
        self.details = Some(details);
        self
    }

    pub fn with_trace_id(mut self, trace_id: String) -> Self {
        self.trace_id = Some(trace_id);
        self
    }
}

/// 应用结果类型别名
pub type AppResult<T> = Result<T, AppError>;

// 实现从常见错误类型的转换
impl From<serde_json::Error> for AppError {
    fn from(err: serde_json::Error) -> Self {
        Self::SerializationError(err.to_string())
    }
}

impl From<std::io::Error> for AppError {
    fn from(err: std::io::Error) -> Self {
        Self::InternalError {
            message: err.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_codes() {
        let err = AppError::InvalidToken;
        assert_eq!(err.error_code(), 101001);
        assert_eq!(err.http_status(), 401);
    }

    #[test]
    fn test_error_response() {
        let err = AppError::ValidationError {
            message: "invalid input".to_string(),
        };
        let response = ErrorResponse::new(&err);
        assert_eq!(response.code, 900001);
        assert!(response.message.contains("invalid input"));
    }
}
