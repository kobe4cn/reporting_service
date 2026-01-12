//! 元数据服务
//!
//! 管理数据源的元数据信息 (schemas, tables, columns)

use std::sync::Arc;

use sea_orm::DatabaseConnection;
use serde::{Deserialize, Serialize};

/// 元数据服务错误
#[derive(Debug, thiserror::Error)]
pub enum MetadataServiceError {
    #[error("数据源不存在")]
    DataSourceNotFound,
    #[error("元数据不存在")]
    MetadataNotFound,
    #[error("查询失败: {0}")]
    QueryFailed(String),
    #[error("数据库错误: {0}")]
    Database(#[from] sea_orm::DbErr),
}

/// Schema 信息
#[derive(Debug, Serialize, Deserialize)]
pub struct SchemaInfo {
    pub name: String,
    pub table_count: u32,
    pub is_system: bool,
}

/// 表信息
#[derive(Debug, Serialize, Deserialize)]
pub struct TableInfo {
    pub schema: String,
    pub name: String,
    pub table_type: TableType,
    pub row_count: Option<u64>,
    pub size_bytes: Option<u64>,
    pub column_count: u32,
    pub comment: Option<String>,
    pub primary_key: Option<Vec<String>>,
}

/// 表类型
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TableType {
    Table,
    View,
    MaterializedView,
}

/// 列信息
#[derive(Debug, Serialize, Deserialize)]
pub struct ColumnInfo {
    pub name: String,
    pub ordinal_position: u32,
    pub data_type: String,
    pub nullable: bool,
    pub is_primary_key: bool,
    pub is_foreign_key: bool,
    pub default_value: Option<String>,
    pub comment: Option<String>,
    pub referenced_table: Option<String>,
    pub referenced_column: Option<String>,
}

/// 元数据服务
pub struct MetadataService {
    db: Arc<DatabaseConnection>,
}

impl MetadataService {
    /// 创建元数据服务实例
    pub fn new(db: Arc<DatabaseConnection>) -> Self {
        Self { db }
    }

    /// 获取 Schema 列表
    pub async fn get_schemas(
        &self,
        datasource_id: &str,
        tenant_id: &str,
    ) -> Result<Vec<SchemaInfo>, MetadataServiceError> {
        // TODO: 从元数据存储获取 schema 列表

        Ok(vec![
            SchemaInfo {
                name: "public".to_string(),
                table_count: 25,
                is_system: false,
            },
            SchemaInfo {
                name: "analytics".to_string(),
                table_count: 12,
                is_system: false,
            },
        ])
    }

    /// 获取表列表
    pub async fn get_tables(
        &self,
        datasource_id: &str,
        tenant_id: &str,
        schema: Option<&str>,
    ) -> Result<Vec<TableInfo>, MetadataServiceError> {
        // TODO: 从元数据存储获取表列表

        Ok(vec![
            TableInfo {
                schema: "public".to_string(),
                name: "users".to_string(),
                table_type: TableType::Table,
                row_count: Some(15000),
                size_bytes: Some(10_485_760),
                column_count: 12,
                comment: Some("User accounts".to_string()),
                primary_key: Some(vec!["id".to_string()]),
            },
        ])
    }

    /// 获取列列表
    pub async fn get_columns(
        &self,
        datasource_id: &str,
        tenant_id: &str,
        schema: &str,
        table: &str,
    ) -> Result<Vec<ColumnInfo>, MetadataServiceError> {
        // TODO: 从元数据存储获取列列表

        Ok(vec![
            ColumnInfo {
                name: "id".to_string(),
                ordinal_position: 1,
                data_type: "uuid".to_string(),
                nullable: false,
                is_primary_key: true,
                is_foreign_key: false,
                default_value: Some("uuid_generate_v4()".to_string()),
                comment: Some("Primary key".to_string()),
                referenced_table: None,
                referenced_column: None,
            },
            ColumnInfo {
                name: "email".to_string(),
                ordinal_position: 2,
                data_type: "varchar(255)".to_string(),
                nullable: false,
                is_primary_key: false,
                is_foreign_key: false,
                default_value: None,
                comment: None,
                referenced_table: None,
                referenced_column: None,
            },
        ])
    }

    /// 搜索元数据
    pub async fn search(
        &self,
        datasource_id: &str,
        tenant_id: &str,
        query: &str,
    ) -> Result<SearchResult, MetadataServiceError> {
        // TODO: 实现全文搜索

        Ok(SearchResult {
            tables: vec![],
            columns: vec![],
        })
    }
}

/// 搜索结果
#[derive(Debug, Serialize)]
pub struct SearchResult {
    pub tables: Vec<TableInfo>,
    pub columns: Vec<ColumnMatch>,
}

/// 列匹配结果
#[derive(Debug, Serialize)]
pub struct ColumnMatch {
    pub schema: String,
    pub table: String,
    pub column: ColumnInfo,
}
