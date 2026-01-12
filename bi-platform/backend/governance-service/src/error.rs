//! # Governance Service Errors
//!
//! 统一错误处理，涵盖数据目录、血缘追踪、策略管理和合规审计等场景。

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use thiserror::Error;

/// Governance 服务错误类型
#[derive(Debug, Error)]
pub enum GovernanceError {
    // 数据目录相关
    #[error("Asset not found: {0}")]
    AssetNotFound(String),

    #[error("Asset already exists: {0}")]
    AssetAlreadyExists(String),

    #[error("Invalid asset type: {0}")]
    InvalidAssetType(String),

    #[error("Classification not found: {0}")]
    ClassificationNotFound(String),

    #[error("Tag not found: {0}")]
    TagNotFound(String),

    #[error("Glossary term not found: {0}")]
    GlossaryTermNotFound(String),

    // 血缘相关
    #[error("Lineage node not found: {0}")]
    LineageNodeNotFound(String),

    #[error("Lineage edge not found: {0}")]
    LineageEdgeNotFound(String),

    #[error("Circular dependency detected: {0}")]
    CircularDependency(String),

    #[error("Invalid lineage depth: maximum is {0}")]
    InvalidLineageDepth(i32),

    // 策略相关
    #[error("Policy not found: {0}")]
    PolicyNotFound(String),

    #[error("Policy already exists: {0}")]
    PolicyAlreadyExists(String),

    #[error("Invalid policy condition: {0}")]
    InvalidPolicyCondition(String),

    #[error("Policy evaluation failed: {0}")]
    PolicyEvaluationFailed(String),

    #[error("Masking rule not found: {0}")]
    MaskingRuleNotFound(String),

    // 合规相关
    #[error("Compliance framework not found: {0}")]
    FrameworkNotFound(String),

    #[error("Compliance requirement not found: {0}")]
    RequirementNotFound(String),

    #[error("Assessment not found: {0}")]
    AssessmentNotFound(String),

    #[error("Finding not found: {0}")]
    FindingNotFound(String),

    // 审计相关
    #[error("Audit event not found: {0}")]
    AuditEventNotFound(String),

    #[error("Invalid audit query: {0}")]
    InvalidAuditQuery(String),

    // 保留策略相关
    #[error("Retention policy not found: {0}")]
    RetentionPolicyNotFound(String),

    #[error("Disposal record not found: {0}")]
    DisposalRecordNotFound(String),

    // 权限相关
    #[error("Access denied: {0}")]
    AccessDenied(String),

    #[error("Insufficient permissions for operation: {0}")]
    InsufficientPermissions(String),

    // 通用错误
    #[error("Validation error: {0}")]
    ValidationError(String),

    #[error("Database error: {0}")]
    DatabaseError(String),

    #[error("Cache error: {0}")]
    CacheError(String),

    #[error("Message queue error: {0}")]
    MessageQueueError(String),

    #[error("Configuration error: {0}")]
    ConfigError(String),

    #[error("Internal error: {0}")]
    InternalError(String),
}

/// API 错误响应体
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: ErrorBody,
}

#[derive(Debug, Serialize)]
pub struct ErrorBody {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}

impl IntoResponse for GovernanceError {
    fn into_response(self) -> Response {
        let (status, code) = match &self {
            // 404 Not Found
            GovernanceError::AssetNotFound(_)
            | GovernanceError::ClassificationNotFound(_)
            | GovernanceError::TagNotFound(_)
            | GovernanceError::GlossaryTermNotFound(_)
            | GovernanceError::LineageNodeNotFound(_)
            | GovernanceError::LineageEdgeNotFound(_)
            | GovernanceError::PolicyNotFound(_)
            | GovernanceError::MaskingRuleNotFound(_)
            | GovernanceError::FrameworkNotFound(_)
            | GovernanceError::RequirementNotFound(_)
            | GovernanceError::AssessmentNotFound(_)
            | GovernanceError::FindingNotFound(_)
            | GovernanceError::AuditEventNotFound(_)
            | GovernanceError::RetentionPolicyNotFound(_)
            | GovernanceError::DisposalRecordNotFound(_) => {
                (StatusCode::NOT_FOUND, "NOT_FOUND")
            }

            // 409 Conflict
            GovernanceError::AssetAlreadyExists(_)
            | GovernanceError::PolicyAlreadyExists(_)
            | GovernanceError::CircularDependency(_) => {
                (StatusCode::CONFLICT, "CONFLICT")
            }

            // 403 Forbidden
            GovernanceError::AccessDenied(_)
            | GovernanceError::InsufficientPermissions(_) => {
                (StatusCode::FORBIDDEN, "FORBIDDEN")
            }

            // 400 Bad Request
            GovernanceError::ValidationError(_)
            | GovernanceError::InvalidAssetType(_)
            | GovernanceError::InvalidPolicyCondition(_)
            | GovernanceError::InvalidLineageDepth(_)
            | GovernanceError::InvalidAuditQuery(_) => {
                (StatusCode::BAD_REQUEST, "BAD_REQUEST")
            }

            // 422 Unprocessable Entity
            GovernanceError::PolicyEvaluationFailed(_) => {
                (StatusCode::UNPROCESSABLE_ENTITY, "POLICY_EVALUATION_FAILED")
            }

            // 500 Internal Server Error
            GovernanceError::DatabaseError(_)
            | GovernanceError::CacheError(_)
            | GovernanceError::MessageQueueError(_)
            | GovernanceError::ConfigError(_)
            | GovernanceError::InternalError(_) => {
                (StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL_ERROR")
            }
        };

        let response = ErrorResponse {
            error: ErrorBody {
                code: code.to_string(),
                message: self.to_string(),
                details: None,
            },
        };

        (status, Json(response)).into_response()
    }
}

impl From<sqlx::Error> for GovernanceError {
    fn from(err: sqlx::Error) -> Self {
        GovernanceError::DatabaseError(err.to_string())
    }
}

impl From<redis::RedisError> for GovernanceError {
    fn from(err: redis::RedisError) -> Self {
        GovernanceError::CacheError(err.to_string())
    }
}

impl From<async_nats::Error> for GovernanceError {
    fn from(err: async_nats::Error) -> Self {
        GovernanceError::MessageQueueError(err.to_string())
    }
}

impl From<serde_json::Error> for GovernanceError {
    fn from(err: serde_json::Error) -> Self {
        GovernanceError::ValidationError(err.to_string())
    }
}

impl From<regex::Error> for GovernanceError {
    fn from(err: regex::Error) -> Self {
        GovernanceError::ValidationError(format!("Invalid regex pattern: {}", err))
    }
}

pub type Result<T> = std::result::Result<T, GovernanceError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_status_codes() {
        let not_found = GovernanceError::AssetNotFound("test".to_string());
        let response = not_found.into_response();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);

        let conflict = GovernanceError::AssetAlreadyExists("test".to_string());
        let response = conflict.into_response();
        assert_eq!(response.status(), StatusCode::CONFLICT);

        let forbidden = GovernanceError::AccessDenied("test".to_string());
        let response = forbidden.into_response();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }
}
