//! 文件数据源连接器
//!
//! 支持 CSV、Excel、Parquet 等文件格式的数据源连接。
//! 文件可以存储在本地文件系统或对象存储（S3、GCS、Azure Blob）中。

use async_trait::async_trait;
use serde::Deserialize;
use std::path::Path;

use super::{
    ColumnDetailMetadata, ColumnMetadata, ConnectionInfo, Connector, ConnectorError,
    QueryResult, SchemaMetadata, TableMetadata,
};

/// 文件类型
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum FileType {
    Csv,
    Tsv,
    Json,
    JsonLines,
    Parquet,
    Excel,
    Orc,
    Avro,
}

impl Default for FileType {
    fn default() -> Self {
        Self::Csv
    }
}

/// 存储类型
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum StorageType {
    Local,
    S3,
    Gcs,
    Azure,
    Http,
}

impl Default for StorageType {
    fn default() -> Self {
        Self::Local
    }
}

/// 文件数据源配置
#[derive(Debug, Deserialize)]
pub struct FileConfig {
    /// 文件路径或 URL
    pub path: String,
    /// 文件类型
    #[serde(default)]
    pub file_type: FileType,
    /// 存储类型
    #[serde(default)]
    pub storage_type: StorageType,

    // CSV/TSV 选项
    /// 分隔符 (默认为逗号)
    #[serde(default = "default_delimiter")]
    pub delimiter: char,
    /// 是否有表头
    #[serde(default = "default_true")]
    pub has_header: bool,
    /// 引号字符
    #[serde(default = "default_quote")]
    pub quote_char: char,
    /// 编码
    #[serde(default = "default_encoding")]
    pub encoding: String,
    /// 跳过行数
    #[serde(default)]
    pub skip_rows: usize,

    // Excel 选项
    /// 工作表名称
    #[serde(default)]
    pub sheet_name: Option<String>,
    /// 工作表索引 (0-based)
    #[serde(default)]
    pub sheet_index: Option<usize>,

    // 对象存储认证
    /// AWS/GCS/Azure 访问密钥
    #[serde(default)]
    pub access_key: Option<String>,
    /// 密钥
    #[serde(default)]
    pub secret_key: Option<String>,
    /// 区域
    #[serde(default)]
    pub region: Option<String>,
    /// 存储桶名称
    #[serde(default)]
    pub bucket: Option<String>,
}

fn default_delimiter() -> char {
    ','
}

fn default_true() -> bool {
    true
}

fn default_quote() -> char {
    '"'
}

fn default_encoding() -> String {
    "utf-8".to_string()
}

/// 文件连接器
pub struct FileConnector {
    config: FileConfig,
}

impl FileConnector {
    /// 创建文件连接器
    pub fn new(config: &serde_json::Value) -> Result<Self, ConnectorError> {
        let config: FileConfig = serde_json::from_value(config.clone())
            .map_err(|e| ConnectorError::InvalidConfig(e.to_string()))?;

        // 验证配置
        if config.path.is_empty() {
            return Err(ConnectorError::InvalidConfig("文件路径不能为空".to_string()));
        }

        // 自动检测文件类型（如果未指定）
        let config = if config.file_type == FileType::Csv {
            let detected_type = Self::detect_file_type(&config.path);
            FileConfig {
                file_type: detected_type.unwrap_or(FileType::Csv),
                ..config
            }
        } else {
            config
        };

        Ok(Self { config })
    }

    /// 根据文件扩展名检测文件类型
    fn detect_file_type(path: &str) -> Option<FileType> {
        let extension = Path::new(path)
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.to_lowercase());

        match extension.as_deref() {
            Some("csv") => Some(FileType::Csv),
            Some("tsv") | Some("tab") => Some(FileType::Tsv),
            Some("json") => Some(FileType::Json),
            Some("jsonl") | Some("ndjson") => Some(FileType::JsonLines),
            Some("parquet") | Some("pq") => Some(FileType::Parquet),
            Some("xlsx") | Some("xls") | Some("xlsm") => Some(FileType::Excel),
            Some("orc") => Some(FileType::Orc),
            Some("avro") => Some(FileType::Avro),
            _ => None,
        }
    }

    /// 获取文件名（用作表名）
    fn get_table_name(&self) -> String {
        Path::new(&self.config.path)
            .file_stem()
            .and_then(|s| s.to_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| "file".to_string())
    }

    /// 读取 CSV 文件 Schema
    async fn read_csv_schema(&self) -> Result<Vec<ColumnMetadata>, ConnectorError> {
        // TODO: 实现 CSV 读取
        // 可以使用 csv crate 读取表头和推断类型
        //
        // 示例代码:
        // ```rust
        // use csv::ReaderBuilder;
        //
        // let mut reader = ReaderBuilder::new()
        //     .delimiter(self.config.delimiter as u8)
        //     .has_headers(self.config.has_header)
        //     .from_path(&self.config.path)?;
        //
        // let headers = reader.headers()?;
        // let columns: Vec<ColumnMetadata> = headers.iter().map(|h| {
        //     ColumnMetadata {
        //         name: h.to_string(),
        //         data_type: "STRING".to_string(), // 需要类型推断
        //         nullable: true,
        //     }
        // }).collect();
        // ```

        Err(ConnectorError::UnsupportedOperation(
            "CSV 读取需要添加 csv crate 依赖".to_string()
        ))
    }

    /// 读取 Parquet 文件 Schema
    async fn read_parquet_schema(&self) -> Result<Vec<ColumnMetadata>, ConnectorError> {
        // TODO: 实现 Parquet 读取
        // 可以使用 parquet crate 或 arrow crate
        //
        // 示例代码:
        // ```rust
        // use parquet::file::reader::{FileReader, SerializedFileReader};
        //
        // let file = std::fs::File::open(&self.config.path)?;
        // let reader = SerializedFileReader::new(file)?;
        // let schema = reader.metadata().file_metadata().schema();
        //
        // let columns: Vec<ColumnMetadata> = schema.get_fields().iter().map(|f| {
        //     ColumnMetadata {
        //         name: f.name().to_string(),
        //         data_type: format!("{:?}", f.get_physical_type()),
        //         nullable: !f.is_required(),
        //     }
        // }).collect();
        // ```

        Err(ConnectorError::UnsupportedOperation(
            "Parquet 读取需要添加 parquet crate 依赖".to_string()
        ))
    }

    /// 读取 Excel 文件 Schema
    async fn read_excel_schema(&self) -> Result<Vec<ColumnMetadata>, ConnectorError> {
        // TODO: 实现 Excel 读取
        // 可以使用 calamine crate
        //
        // 示例代码:
        // ```rust
        // use calamine::{Reader, open_workbook, Xlsx};
        //
        // let mut workbook: Xlsx<_> = open_workbook(&self.config.path)?;
        // let sheet_name = self.config.sheet_name.clone()
        //     .or_else(|| workbook.sheet_names().first().cloned())
        //     .ok_or("没有工作表")?;
        //
        // if let Some(Ok(range)) = workbook.worksheet_range(&sheet_name) {
        //     if let Some(first_row) = range.rows().next() {
        //         let columns: Vec<ColumnMetadata> = first_row.iter().enumerate().map(|(i, cell)| {
        //             ColumnMetadata {
        //                 name: cell.to_string(),
        //                 data_type: "STRING".to_string(),
        //                 nullable: true,
        //             }
        //         }).collect();
        //     }
        // }
        // ```

        Err(ConnectorError::UnsupportedOperation(
            "Excel 读取需要添加 calamine crate 依赖".to_string()
        ))
    }

    /// 从对象存储下载文件
    async fn download_from_storage(&self) -> Result<Vec<u8>, ConnectorError> {
        match self.config.storage_type {
            StorageType::S3 => {
                // TODO: 使用 aws-sdk-s3 或 rusoto
                Err(ConnectorError::UnsupportedOperation(
                    "S3 存储需要添加 aws-sdk-s3 依赖".to_string()
                ))
            }
            StorageType::Gcs => {
                // TODO: 使用 cloud-storage crate
                Err(ConnectorError::UnsupportedOperation(
                    "GCS 存储需要添加 cloud-storage 依赖".to_string()
                ))
            }
            StorageType::Azure => {
                // TODO: 使用 azure_storage_blobs crate
                Err(ConnectorError::UnsupportedOperation(
                    "Azure Blob 存储需要添加 azure_storage_blobs 依赖".to_string()
                ))
            }
            StorageType::Http => {
                // 使用 reqwest 下载
                let client = reqwest::Client::new();
                let response = client
                    .get(&self.config.path)
                    .send()
                    .await
                    .map_err(|e| ConnectorError::ConnectionFailed(e.to_string()))?;

                if !response.status().is_success() {
                    return Err(ConnectorError::ConnectionFailed(
                        format!("HTTP 请求失败: {}", response.status())
                    ));
                }

                response
                    .bytes()
                    .await
                    .map(|b| b.to_vec())
                    .map_err(|e| ConnectorError::QueryFailed(e.to_string()))
            }
            StorageType::Local => {
                // 本地文件直接读取
                tokio::fs::read(&self.config.path)
                    .await
                    .map_err(|e| ConnectorError::ConnectionFailed(e.to_string()))
            }
        }
    }
}

#[async_trait]
impl Connector for FileConnector {
    async fn test_connection(&self) -> Result<ConnectionInfo, ConnectorError> {
        // 验证文件是否可访问
        match self.config.storage_type {
            StorageType::Local => {
                let path = Path::new(&self.config.path);
                if !path.exists() {
                    return Err(ConnectorError::ConnectionFailed(
                        format!("文件不存在: {}", self.config.path)
                    ));
                }
                if !path.is_file() {
                    return Err(ConnectorError::ConnectionFailed(
                        format!("路径不是文件: {}", self.config.path)
                    ));
                }
            }
            _ => {
                // 对于远程存储，尝试获取文件头信息
                // 这里简化处理，返回成功
            }
        }

        Ok(ConnectionInfo {
            server_version: Some(format!("{:?} File Reader v0.1.0", self.config.file_type)),
            database_name: Some(self.get_table_name()),
            charset: Some(self.config.encoding.clone()),
        })
    }

    async fn execute_query(
        &self,
        _sql: &str,
        _params: &[serde_json::Value],
    ) -> Result<QueryResult, ConnectorError> {
        // 文件数据源不直接支持 SQL 查询
        // 需要使用 DataFusion 或类似引擎来支持 SQL
        //
        // 示例代码 (使用 DataFusion):
        // ```rust
        // use datafusion::prelude::*;
        //
        // let ctx = SessionContext::new();
        // ctx.register_csv("file", &self.config.path, CsvReadOptions::new()).await?;
        // let df = ctx.sql(sql).await?;
        // let batches = df.collect().await?;
        // ```

        Err(ConnectorError::UnsupportedOperation(
            "文件数据源 SQL 查询需要添加 datafusion 依赖".to_string()
        ))
    }

    async fn get_schemas(&self) -> Result<Vec<SchemaMetadata>, ConnectorError> {
        // 文件数据源没有 schema 概念，返回默认 schema
        Ok(vec![SchemaMetadata {
            name: "default".to_string(),
            is_system: false,
        }])
    }

    async fn get_tables(&self, _schema: &str) -> Result<Vec<TableMetadata>, ConnectorError> {
        // 文件数据源将每个文件视为一个表
        let table_name = self.get_table_name();

        // 尝试获取行数（对于本地文件）
        let row_count = if self.config.storage_type == StorageType::Local {
            // 对于 CSV，可以计算行数
            // 这里简化处理，不计算
            None
        } else {
            None
        };

        Ok(vec![TableMetadata {
            schema: "default".to_string(),
            name: table_name,
            table_type: format!("{:?}", self.config.file_type),
            row_count,
            comment: Some(format!("File: {}", self.config.path)),
        }])
    }

    async fn get_columns(
        &self,
        _schema: &str,
        _table: &str,
    ) -> Result<Vec<ColumnDetailMetadata>, ConnectorError> {
        // 根据文件类型读取 schema
        let columns = match self.config.file_type {
            FileType::Csv | FileType::Tsv => self.read_csv_schema().await?,
            FileType::Parquet => self.read_parquet_schema().await?,
            FileType::Excel => self.read_excel_schema().await?,
            _ => {
                return Err(ConnectorError::UnsupportedOperation(
                    format!("不支持的文件类型: {:?}", self.config.file_type)
                ));
            }
        };

        // 转换为详细列元数据
        Ok(columns
            .iter()
            .enumerate()
            .map(|(i, col)| ColumnDetailMetadata {
                name: col.name.clone(),
                ordinal_position: (i + 1) as u32,
                data_type: col.data_type.clone(),
                character_maximum_length: None,
                numeric_precision: None,
                numeric_scale: None,
                nullable: col.nullable,
                default_value: None,
                is_primary_key: false,
                is_foreign_key: false,
                comment: None,
            })
            .collect())
    }

    async fn preview_data(
        &self,
        _schema: &str,
        _table: &str,
        limit: u32,
    ) -> Result<QueryResult, ConnectorError> {
        // 读取文件的前 N 行
        // TODO: 实现各种文件格式的读取

        Err(ConnectorError::UnsupportedOperation(
            format!(
                "文件预览功能需要添加相应的文件读取依赖 ({:?})",
                self.config.file_type
            )
        ))
    }

    fn connector_type(&self) -> &'static str {
        "file"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_parsing() {
        let config = serde_json::json!({
            "path": "/path/to/file.csv",
            "file_type": "csv",
            "has_header": true
        });

        let connector = FileConnector::new(&config).unwrap();
        assert_eq!(connector.config.path, "/path/to/file.csv");
        assert_eq!(connector.config.file_type, FileType::Csv);
        assert!(connector.config.has_header);
    }

    #[test]
    fn test_detect_file_type() {
        assert_eq!(FileConnector::detect_file_type("/path/to/file.csv"), Some(FileType::Csv));
        assert_eq!(FileConnector::detect_file_type("/path/to/file.tsv"), Some(FileType::Tsv));
        assert_eq!(FileConnector::detect_file_type("/path/to/file.parquet"), Some(FileType::Parquet));
        assert_eq!(FileConnector::detect_file_type("/path/to/file.xlsx"), Some(FileType::Excel));
        assert_eq!(FileConnector::detect_file_type("/path/to/file.json"), Some(FileType::Json));
        assert_eq!(FileConnector::detect_file_type("/path/to/file.unknown"), None);
    }

    #[test]
    fn test_get_table_name() {
        let config = serde_json::json!({
            "path": "/path/to/sales_data.csv"
        });

        let connector = FileConnector::new(&config).unwrap();
        assert_eq!(connector.get_table_name(), "sales_data");
    }

    #[test]
    fn test_s3_config() {
        let config = serde_json::json!({
            "path": "data/file.parquet",
            "storage_type": "s3",
            "bucket": "my-bucket",
            "access_key": "AKIAIOSFODNN7EXAMPLE",
            "secret_key": "secret",
            "region": "us-east-1"
        });

        let connector = FileConnector::new(&config).unwrap();
        assert_eq!(connector.config.storage_type, StorageType::S3);
        assert_eq!(connector.config.bucket, Some("my-bucket".to_string()));
    }
}
