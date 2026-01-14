//! 文件数据源连接器
//!
//! 支持 CSV、Excel、Parquet 等文件格式的数据源连接。
//! 使用 Apache DataFusion 作为 SQL 查询引擎，支持对文件执行 SQL 查询。
//!
//! ## 支持的文件类型
//! - CSV/TSV: 使用 DataFusion 原生支持
//! - Parquet: 使用 DataFusion 原生支持
//! - Excel: 先转换为内存 CSV，再使用 DataFusion 查询
//!
//! ## 支持的 SQL 功能
//! - SELECT, WHERE, GROUP BY, ORDER BY, LIMIT
//! - 聚合函数: SUM, AVG, COUNT, MIN, MAX
//! - 条件表达式: CASE WHEN, IF (通过 CASE 实现)
//! - 数学运算: +, -, *, /

use async_trait::async_trait;
use datafusion::prelude::*;
use datafusion::arrow::array::Array;
use datafusion::arrow::datatypes::DataType as ArrowDataType;
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::{
    ColumnDetailMetadata, ColumnMetadata, ConnectionInfo, Connector, ConnectorError,
    QueryResult, SchemaMetadata, TableMetadata,
};

/// 展开路径中的 ~ 为用户 home 目录
fn expand_tilde(path: &str) -> PathBuf {
    if path.starts_with("~/") {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join(&path[2..]);
        }
    } else if path == "~" {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home);
        }
    }
    PathBuf::from(path)
}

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
        use csv::ReaderBuilder;

        let path = expand_tilde(&self.config.path);

        // 检查文件是否存在
        if !path.exists() {
            return Err(ConnectorError::ConnectionFailed(format!(
                "文件不存在: {}",
                path.display()
            )));
        }

        // 确定分隔符
        let delimiter = match self.config.file_type {
            FileType::Tsv => b'\t',
            _ => self.config.delimiter as u8,
        };

        // 创建 CSV Reader
        let mut reader = ReaderBuilder::new()
            .delimiter(delimiter)
            .has_headers(self.config.has_header)
            .quote(self.config.quote_char as u8)
            .from_path(&path)
            .map_err(|e| ConnectorError::ConnectionFailed(format!("无法打开文件: {}", e)))?;

        // 获取列名
        let columns: Vec<ColumnMetadata> = if self.config.has_header {
            // 从表头获取列名
            let headers = reader
                .headers()
                .map_err(|e| ConnectorError::QueryFailed(format!("读取表头失败: {}", e)))?;

            headers
                .iter()
                .map(|h| ColumnMetadata {
                    name: h.to_string(),
                    data_type: "string".to_string(), // CSV 默认为字符串类型
                    nullable: true,
                })
                .collect()
        } else {
            // 无表头时，读取第一行来确定列数，并生成默认列名
            let mut records = reader.records();
            if let Some(first_record) = records.next() {
                let record = first_record
                    .map_err(|e| ConnectorError::QueryFailed(format!("读取数据失败: {}", e)))?;

                (0..record.len())
                    .map(|i| ColumnMetadata {
                        name: format!("column_{}", i + 1),
                        data_type: "string".to_string(),
                        nullable: true,
                    })
                    .collect()
            } else {
                return Err(ConnectorError::QueryFailed("文件为空".to_string()));
            }
        };

        if columns.is_empty() {
            return Err(ConnectorError::QueryFailed("未找到任何列".to_string()));
        }

        Ok(columns)
    }

    /// 读取 Parquet 文件 Schema
    ///
    /// 使用 Arrow 的 Parquet 模块读取文件 schema
    async fn read_parquet_schema(&self) -> Result<Vec<ColumnMetadata>, ConnectorError> {
        use datafusion::parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;
        use std::fs::File;

        let path = expand_tilde(&self.config.path);

        if !path.exists() {
            return Err(ConnectorError::ConnectionFailed(format!(
                "文件不存在: {}",
                path.display()
            )));
        }

        // 打开文件并读取 schema
        let file = File::open(&path)
            .map_err(|e| ConnectorError::ConnectionFailed(format!("无法打开文件: {}", e)))?;

        let builder = ParquetRecordBatchReaderBuilder::try_new(file)
            .map_err(|e| ConnectorError::QueryFailed(format!("无法读取 Parquet 文件: {}", e)))?;

        let schema = builder.schema();

        // 转换为 ColumnMetadata
        let columns: Vec<ColumnMetadata> = schema.fields().iter().map(|field| {
            ColumnMetadata {
                name: field.name().clone(),
                data_type: arrow_type_to_string(field.data_type()),
                nullable: field.is_nullable(),
            }
        }).collect();

        if columns.is_empty() {
            return Err(ConnectorError::QueryFailed("Parquet 文件中没有列".to_string()));
        }

        Ok(columns)
    }

    /// 读取 Excel 文件 Schema
    async fn read_excel_schema(&self) -> Result<Vec<ColumnMetadata>, ConnectorError> {
        use calamine::{open_workbook_auto, Reader, DataType};

        let path = expand_tilde(&self.config.path);

        // 检查文件是否存在
        if !path.exists() {
            return Err(ConnectorError::ConnectionFailed(format!(
                "文件不存在: {}",
                path.display()
            )));
        }

        // 打开工作簿（自动检测格式：xlsx, xls, xlsb, ods）
        let mut workbook = open_workbook_auto(&path)
            .map_err(|e| ConnectorError::ConnectionFailed(format!("无法打开 Excel 文件: {}", e)))?;

        // 获取工作表名称
        let sheet_names = workbook.sheet_names().to_vec();
        if sheet_names.is_empty() {
            return Err(ConnectorError::QueryFailed("Excel 文件中没有工作表".to_string()));
        }

        // 确定要读取的工作表
        let sheet_name = self.config.sheet_name.clone()
            .or_else(|| {
                // 如果指定了 sheet_index，使用索引获取
                self.config.sheet_index.and_then(|idx| sheet_names.get(idx).cloned())
            })
            .unwrap_or_else(|| sheet_names[0].clone());

        // 获取工作表数据
        let range = workbook
            .worksheet_range(&sheet_name)
            .ok_or_else(|| ConnectorError::QueryFailed(format!("工作表 '{}' 不存在", sheet_name)))?
            .map_err(|e| ConnectorError::QueryFailed(format!("无法读取工作表 '{}': {}", sheet_name, e)))?;

        // 跳过指定的行数
        let skip_rows = self.config.skip_rows;
        let rows: Vec<Vec<DataType>> = range.rows().skip(skip_rows).map(|r| r.to_vec()).collect();

        if rows.is_empty() {
            return Err(ConnectorError::QueryFailed("工作表为空".to_string()));
        }

        // 获取第一行作为列名
        let columns: Vec<ColumnMetadata> = if self.config.has_header {
            // 第一行作为表头
            let header_row = &rows[0];
            header_row
                .iter()
                .enumerate()
                .map(|(i, cell): (usize, &DataType)| {
                    let name = cell.to_string();
                    ColumnMetadata {
                        name: if name.is_empty() { format!("column_{}", i + 1) } else { name },
                        data_type: "string".to_string(),
                        nullable: true,
                    }
                })
                .collect()
        } else {
            // 无表头时，根据第一行数据生成默认列名
            let first_row = &rows[0];
            (0..first_row.len())
                .map(|i| ColumnMetadata {
                    name: format!("column_{}", i + 1),
                    data_type: "string".to_string(),
                    nullable: true,
                })
                .collect()
        };

        if columns.is_empty() {
            return Err(ConnectorError::QueryFailed("未找到任何列".to_string()));
        }

        Ok(columns)
    }

    /// 创建 DataFusion 会话并注册文件表
    ///
    /// 根据文件类型（CSV/TSV/Parquet/Excel）注册相应的表到 DataFusion 上下文中。
    /// 对于非 UTF-8 编码的 CSV 文件，会先进行编码转换。
    async fn create_datafusion_context(&self) -> Result<(SessionContext, String), ConnectorError> {
        let table_name = self.get_table_name();
        self.create_datafusion_context_with_name(&table_name).await
    }

    /// 创建 DataFusion 会话并用指定的表名注册文件表
    ///
    /// 对于 CSV/TSV/Excel 始终使用内存表方式，确保编码处理正确且表名一致。
    async fn create_datafusion_context_with_name(&self, table_name: &str) -> Result<(SessionContext, String), ConnectorError> {
        let ctx = SessionContext::new();
        let table_name = table_name.to_string();
        let path = expand_tilde(&self.config.path);
        let path_str = path.to_string_lossy().to_string();

        match self.config.file_type {
            FileType::Csv | FileType::Tsv => {
                // 始终使用内存表方式，确保编码处理正确
                // 首先尝试指定编码，如果是 UTF-8 则尝试直接读取
                let encoding = self.config.encoding.to_lowercase();

                let record_batch = if matches!(encoding.as_str(), "utf-8" | "utf8" | "") {
                    // 尝试 UTF-8，如果失败则自动检测
                    match self.csv_to_record_batch_utf8().await {
                        Ok(batch) => batch,
                        Err(_) => {
                            // UTF-8 失败，尝试自动检测编码
                            self.csv_to_record_batch_auto_encoding().await?
                        }
                    }
                } else {
                    // 使用指定的编码
                    self.csv_to_record_batch_with_encoding().await?
                };

                let provider = datafusion::datasource::MemTable::try_new(
                    record_batch.schema(),
                    vec![vec![record_batch]],
                ).map_err(|e| ConnectorError::QueryFailed(format!("创建内存表失败: {}", e)))?;

                ctx.register_table(&table_name, Arc::new(provider))
                    .map_err(|e| ConnectorError::QueryFailed(format!("注册 CSV 表失败: {}", e)))?;
            }
            FileType::Parquet => {
                let options = ParquetReadOptions::default();
                ctx.register_parquet(&table_name, &path_str, options)
                    .await
                    .map_err(|e| ConnectorError::QueryFailed(format!("注册 Parquet 文件失败: {}", e)))?;
            }
            FileType::Excel => {
                // Excel 转换为内存表
                let record_batch = self.excel_to_record_batch().await?;
                let provider = datafusion::datasource::MemTable::try_new(
                    record_batch.schema(),
                    vec![vec![record_batch]],
                ).map_err(|e| ConnectorError::QueryFailed(format!("创建内存表失败: {}", e)))?;

                ctx.register_table(&table_name, Arc::new(provider))
                    .map_err(|e| ConnectorError::QueryFailed(format!("注册 Excel 表失败: {}", e)))?;
            }
            _ => {
                return Err(ConnectorError::UnsupportedOperation(
                    format!("DataFusion 查询暂不支持文件类型: {:?}", self.config.file_type)
                ));
            }
        }

        Ok((ctx, table_name))
    }

    /// 使用 UTF-8 编码读取 CSV 文件并转换为 Arrow RecordBatch
    async fn csv_to_record_batch_utf8(&self) -> Result<datafusion::arrow::record_batch::RecordBatch, ConnectorError> {
        let path = expand_tilde(&self.config.path);

        // 读取文件内容
        let content = std::fs::read_to_string(&path)
            .map_err(|e| ConnectorError::ConnectionFailed(format!("无法读取文件（UTF-8）: {}", e)))?;

        self.parse_csv_string(&content).await
    }

    /// 使用指定编码读取 CSV 文件并转换为 Arrow RecordBatch
    async fn csv_to_record_batch_with_encoding(&self) -> Result<datafusion::arrow::record_batch::RecordBatch, ConnectorError> {
        use encoding_rs::*;

        let path = expand_tilde(&self.config.path);

        // 读取文件内容
        let bytes = std::fs::read(&path)
            .map_err(|e| ConnectorError::ConnectionFailed(format!("无法读取文件: {}", e)))?;

        // 根据配置的编码进行转换
        let encoding = match self.config.encoding.to_lowercase().as_str() {
            "gbk" | "gb2312" | "gb18030" => GBK,
            "big5" => BIG5,
            "shift_jis" | "shift-jis" | "sjis" => SHIFT_JIS,
            "euc-jp" => EUC_JP,
            "euc-kr" => EUC_KR,
            "iso-8859-1" | "latin1" => WINDOWS_1252,
            "windows-1252" => WINDOWS_1252,
            "windows-1251" => WINDOWS_1251,
            _ => GBK, // 默认尝试 GBK
        };

        let (cow, _, had_errors) = encoding.decode(&bytes);
        if had_errors {
            return Err(ConnectorError::QueryFailed(format!(
                "文件编码转换失败，请检查文件编码是否为 {}",
                self.config.encoding
            )));
        }

        self.parse_csv_string(&cow).await
    }

    /// 自动检测编码并读取 CSV 文件
    async fn csv_to_record_batch_auto_encoding(&self) -> Result<datafusion::arrow::record_batch::RecordBatch, ConnectorError> {
        use encoding_rs::*;

        let path = expand_tilde(&self.config.path);

        // 读取文件内容
        let bytes = std::fs::read(&path)
            .map_err(|e| ConnectorError::ConnectionFailed(format!("无法读取文件: {}", e)))?;

        // 尝试常见的编码
        let encodings = [GBK, BIG5, SHIFT_JIS, WINDOWS_1252, UTF_16LE, UTF_16BE];

        for encoding in encodings {
            let (cow, _, had_errors) = encoding.decode(&bytes);
            if !had_errors {
                // 尝试解析 CSV，如果成功则返回
                if let Ok(batch) = self.parse_csv_string(&cow).await {
                    return Ok(batch);
                }
            }
        }

        Err(ConnectorError::QueryFailed(
            "无法检测文件编码，请在数据源配置中指定正确的编码（如 GBK、UTF-8 等）".to_string()
        ))
    }

    /// 解析 CSV 字符串为 Arrow RecordBatch
    ///
    /// 自动推断每列的数据类型（整数、浮点数、布尔值、字符串）
    async fn parse_csv_string(&self, content: &str) -> Result<datafusion::arrow::record_batch::RecordBatch, ConnectorError> {
        use datafusion::arrow::array::{StringArray, Int64Array, Float64Array, BooleanArray};
        use datafusion::arrow::datatypes::{Schema, Field, DataType};
        use datafusion::arrow::record_batch::RecordBatch;

        let delimiter = match self.config.file_type {
            FileType::Tsv => '\t',
            _ => self.config.delimiter,
        };

        let mut lines: Vec<Vec<String>> = Vec::new();
        let mut current_line = String::new();
        let mut in_quotes = false;

        // 简单的 CSV 解析（处理引号内的换行）
        for ch in content.chars() {
            match ch {
                '"' if self.config.quote_char == '"' => {
                    in_quotes = !in_quotes;
                    current_line.push(ch);
                }
                '\n' if !in_quotes => {
                    if !current_line.is_empty() {
                        let fields: Vec<String> = parse_csv_line(&current_line, delimiter, self.config.quote_char);
                        lines.push(fields);
                    }
                    current_line.clear();
                }
                '\r' => {} // 忽略 CR
                _ => current_line.push(ch),
            }
        }
        // 处理最后一行
        if !current_line.is_empty() {
            let fields = parse_csv_line(&current_line, delimiter, self.config.quote_char);
            lines.push(fields);
        }

        if lines.is_empty() {
            return Err(ConnectorError::QueryFailed("CSV 文件为空".to_string()));
        }

        // 确定列名和数据起始行
        let (column_names, data_start): (Vec<String>, usize) = if self.config.has_header {
            let names = lines[0].iter().enumerate().map(|(i, name)| {
                let name = name.trim();
                if name.is_empty() { format!("column_{}", i + 1) } else { name.to_string() }
            }).collect();
            (names, 1)
        } else {
            let names = (0..lines[0].len()).map(|i| format!("column_{}", i + 1)).collect();
            (names, 0)
        };

        let num_cols = column_names.len();

        // 构建列数据
        let mut columns: Vec<Vec<String>> = vec![Vec::new(); num_cols];
        for line in lines.iter().skip(data_start) {
            for (i, field) in line.iter().enumerate() {
                if i < num_cols {
                    columns[i].push(field.clone());
                }
            }
            // 如果行的字段数少于列数，补空字符串
            for i in line.len()..num_cols {
                columns[i].push(String::new());
            }
        }

        // 推断每列的数据类型
        let column_types: Vec<InferredType> = columns.iter()
            .map(|col| infer_column_type(col))
            .collect();

        // 构建 Schema 和 Arrays
        let mut fields: Vec<Field> = Vec::new();
        let mut arrays: Vec<Arc<dyn Array>> = Vec::new();

        for (i, col) in columns.iter().enumerate() {
            let col_name = &column_names[i];
            let col_type = &column_types[i];

            match col_type {
                InferredType::Integer => {
                    fields.push(Field::new(col_name, DataType::Int64, true));
                    let arr: Int64Array = col.iter()
                        .map(|v| {
                            if v.is_empty() {
                                None
                            } else {
                                v.parse::<i64>().ok()
                            }
                        })
                        .collect();
                    arrays.push(Arc::new(arr) as Arc<dyn Array>);
                }
                InferredType::Float => {
                    fields.push(Field::new(col_name, DataType::Float64, true));
                    let arr: Float64Array = col.iter()
                        .map(|v| {
                            if v.is_empty() {
                                None
                            } else {
                                v.parse::<f64>().ok()
                            }
                        })
                        .collect();
                    arrays.push(Arc::new(arr) as Arc<dyn Array>);
                }
                InferredType::Boolean => {
                    fields.push(Field::new(col_name, DataType::Boolean, true));
                    let arr: BooleanArray = col.iter()
                        .map(|v| {
                            let v_lower = v.to_lowercase();
                            if v.is_empty() {
                                None
                            } else if v_lower == "true" || v_lower == "1" || v_lower == "yes" {
                                Some(true)
                            } else if v_lower == "false" || v_lower == "0" || v_lower == "no" {
                                Some(false)
                            } else {
                                None
                            }
                        })
                        .collect();
                    arrays.push(Arc::new(arr) as Arc<dyn Array>);
                }
                InferredType::String => {
                    fields.push(Field::new(col_name, DataType::Utf8, true));
                    let arr = StringArray::from(col.clone());
                    arrays.push(Arc::new(arr) as Arc<dyn Array>);
                }
            }
        }

        let schema = Arc::new(Schema::new(fields));

        RecordBatch::try_new(schema, arrays)
            .map_err(|e| ConnectorError::QueryFailed(format!("创建 RecordBatch 失败: {}", e)))
    }

    /// 将 Excel 文件转换为 Arrow RecordBatch
    async fn excel_to_record_batch(&self) -> Result<datafusion::arrow::record_batch::RecordBatch, ConnectorError> {
        use calamine::{open_workbook_auto, Reader, DataType as CalamineDataType};
        use datafusion::arrow::array::{StringArray, Float64Array, Int64Array, BooleanArray};
        use datafusion::arrow::datatypes::{Schema, Field, DataType};
        use datafusion::arrow::record_batch::RecordBatch;

        let path = expand_tilde(&self.config.path);

        let mut workbook = open_workbook_auto(&path)
            .map_err(|e| ConnectorError::ConnectionFailed(format!("无法打开 Excel 文件: {}", e)))?;

        let sheet_names = workbook.sheet_names().to_vec();
        if sheet_names.is_empty() {
            return Err(ConnectorError::QueryFailed("Excel 文件中没有工作表".to_string()));
        }

        let sheet_name = self.config.sheet_name.clone()
            .or_else(|| self.config.sheet_index.and_then(|idx| sheet_names.get(idx).cloned()))
            .unwrap_or_else(|| sheet_names[0].clone());

        let range = workbook
            .worksheet_range(&sheet_name)
            .ok_or_else(|| ConnectorError::QueryFailed(format!("工作表 '{}' 不存在", sheet_name)))?
            .map_err(|e| ConnectorError::QueryFailed(format!("无法读取工作表: {}", e)))?;

        let skip_rows = self.config.skip_rows;
        let rows: Vec<Vec<CalamineDataType>> = range.rows().skip(skip_rows).map(|r| r.to_vec()).collect();

        if rows.is_empty() {
            return Err(ConnectorError::QueryFailed("工作表为空".to_string()));
        }

        // 确定列名
        let (column_names, data_start): (Vec<String>, usize) = if self.config.has_header {
            let names = rows[0].iter().enumerate().map(|(i, cell)| {
                let name = cell.to_string();
                if name.is_empty() { format!("column_{}", i + 1) } else { name }
            }).collect();
            (names, 1)
        } else {
            let names = (0..rows[0].len()).map(|i| format!("column_{}", i + 1)).collect();
            (names, 0)
        };

        let num_cols = column_names.len();

        // 将所有数据作为字符串处理（简化类型推断）
        let mut columns: Vec<Vec<String>> = vec![Vec::new(); num_cols];
        for row in rows.iter().skip(data_start) {
            for (i, cell) in row.iter().enumerate() {
                if i < num_cols {
                    columns[i].push(cell.to_string());
                }
            }
        }

        // 构建 Schema 和 Arrays
        let fields: Vec<Field> = column_names.iter()
            .map(|name| Field::new(name, DataType::Utf8, true))
            .collect();
        let schema = Arc::new(Schema::new(fields));

        let arrays: Vec<Arc<dyn Array>> = columns.iter()
            .map(|col| Arc::new(StringArray::from(col.clone())) as Arc<dyn Array>)
            .collect();

        RecordBatch::try_new(schema, arrays)
            .map_err(|e| ConnectorError::QueryFailed(format!("创建 RecordBatch 失败: {}", e)))
    }

    /// 将 Arrow RecordBatch 转换为 JSON 格式的查询结果
    fn record_batches_to_query_result(
        &self,
        batches: &[datafusion::arrow::record_batch::RecordBatch],
    ) -> Result<QueryResult, ConnectorError> {
        use datafusion::arrow::array::*;

        if batches.is_empty() {
            return Ok(QueryResult {
                columns: vec![],
                rows: vec![],
                row_count: 0,
                affected_rows: None,
            });
        }

        // 获取列元数据
        let schema = batches[0].schema();
        let columns: Vec<ColumnMetadata> = schema.fields().iter().map(|field| {
            ColumnMetadata {
                name: field.name().clone(),
                data_type: arrow_type_to_string(field.data_type()),
                nullable: field.is_nullable(),
            }
        }).collect();

        // 转换数据行
        let mut rows: Vec<Vec<serde_json::Value>> = Vec::new();

        for batch in batches {
            for row_idx in 0..batch.num_rows() {
                let mut row: Vec<serde_json::Value> = Vec::new();

                for col_idx in 0..batch.num_columns() {
                    let array = batch.column(col_idx);
                    let value = array_value_to_json(array, row_idx);
                    row.push(value);
                }

                rows.push(row);
            }
        }

        let row_count = rows.len() as u64;

        Ok(QueryResult {
            columns,
            rows,
            row_count,
            affected_rows: None,
        })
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
                // 本地文件直接读取，需要展开 ~ 路径
                let expanded_path = expand_tilde(&self.config.path);
                tokio::fs::read(&expanded_path)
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
                // 展开 ~ 为 home 目录
                let expanded_path = expand_tilde(&self.config.path);
                if !expanded_path.exists() {
                    return Err(ConnectorError::ConnectionFailed(
                        format!("文件不存在: {} (展开后: {})",
                            self.config.path,
                            expanded_path.display())
                    ));
                }
                if !expanded_path.is_file() {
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
        sql: &str,
        _params: &[serde_json::Value],
    ) -> Result<QueryResult, ConnectorError> {
        // 从 SQL 中提取表名
        let table_name_from_sql = extract_table_name_from_sql(sql)
            .unwrap_or_else(|| self.get_table_name());

        // 使用固定的内部表名 "data_table"，避免大小写和特殊字符问题
        let internal_table_name = "data_table";

        // 创建 DataFusion 上下文并用内部表名注册文件
        let (ctx, _) = self.create_datafusion_context_with_name(internal_table_name).await?;

        // 替换 SQL 中的表名为内部表名
        // 支持带引号和不带引号的情况
        let final_sql = sql
            .replace(&format!("\"{}\"", table_name_from_sql), internal_table_name)
            .replace(&format!(" {} ", table_name_from_sql), &format!(" {} ", internal_table_name))
            .replace(&format!(" {}\n", table_name_from_sql), &format!(" {}\n", internal_table_name))
            .replace(&format!("FROM {}", table_name_from_sql), &format!("FROM {}", internal_table_name));

        tracing::debug!(
            original_sql = %sql,
            final_sql = %final_sql,
            original_table = %table_name_from_sql,
            internal_table = %internal_table_name,
            "Executing SQL with replaced table name"
        );

        // 执行 SQL 查询
        let df = ctx.sql(&final_sql)
            .await
            .map_err(|e| ConnectorError::QueryFailed(format!("SQL 解析失败: {}", e)))?;

        // 收集结果
        let batches = df.collect()
            .await
            .map_err(|e| ConnectorError::QueryFailed(format!("查询执行失败: {}", e)))?;

        // 转换为 QueryResult
        self.record_batches_to_query_result(&batches)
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
        // 使用固定的内部表名，避免大小写问题
        let internal_table_name = "data_table";

        // 创建 DataFusion 上下文
        let (ctx, _) = self.create_datafusion_context_with_name(internal_table_name).await?;

        let sql = format!("SELECT * FROM {} LIMIT {}", internal_table_name, limit);

        let df = ctx.sql(&sql)
            .await
            .map_err(|e| ConnectorError::QueryFailed(format!("预览查询失败: {}", e)))?;

        let batches = df.collect()
            .await
            .map_err(|e| ConnectorError::QueryFailed(format!("预览执行失败: {}", e)))?;

        self.record_batches_to_query_result(&batches)
    }

    fn connector_type(&self) -> &'static str {
        "file"
    }
}

/// CSV 列数据类型推断结果
#[derive(Debug, Clone, PartialEq)]
enum InferredType {
    Integer,
    Float,
    Boolean,
    String,
}

/// 根据列中的值推断数据类型
///
/// 采样策略：
/// - 空值不参与类型判断
/// - 如果所有非空值都能解析为整数，则为 Integer
/// - 如果所有非空值都能解析为浮点数（包括整数），则为 Float
/// - 如果所有非空值都是布尔值（true/false/yes/no/1/0），则为 Boolean
/// - 否则为 String
fn infer_column_type(values: &[String]) -> InferredType {
    let mut has_non_empty = false;
    let mut all_integers = true;
    let mut all_floats = true;
    let mut all_booleans = true;

    for v in values {
        let v = v.trim();
        if v.is_empty() {
            continue;
        }
        has_non_empty = true;

        // 检查是否为布尔值
        let v_lower = v.to_lowercase();
        if !matches!(v_lower.as_str(), "true" | "false" | "yes" | "no" | "1" | "0") {
            all_booleans = false;
        }

        // 检查是否为整数
        if v.parse::<i64>().is_err() {
            all_integers = false;
        }

        // 检查是否为浮点数
        if v.parse::<f64>().is_err() {
            all_floats = false;
        }
    }

    // 如果没有非空值，默认为 String
    if !has_non_empty {
        return InferredType::String;
    }

    // 优先级：Integer > Float > Boolean > String
    // 注意：布尔值 1/0 也可以被解析为整数，所以优先判断整数
    if all_integers {
        InferredType::Integer
    } else if all_floats {
        InferredType::Float
    } else if all_booleans {
        InferredType::Boolean
    } else {
        InferredType::String
    }
}

/// 从 SQL 语句中提取表名
///
/// 支持以下格式：
/// - FROM "table_name"
/// - FROM table_name
/// - from "table_name"
/// - from table_name
fn extract_table_name_from_sql(sql: &str) -> Option<String> {
    let sql_upper = sql.to_uppercase();

    // 查找 FROM 关键字的位置
    let from_pos = sql_upper.find(" FROM ")?;
    let after_from = &sql[from_pos + 6..]; // 跳过 " FROM "

    // 跳过空白字符
    let trimmed = after_from.trim_start();

    // 解析表名
    if trimmed.starts_with('"') {
        // 带引号的表名
        let end_quote = trimmed[1..].find('"')?;
        Some(trimmed[1..end_quote + 1].to_string())
    } else {
        // 不带引号的表名
        let end = trimmed.find(|c: char| c.is_whitespace() || c == ')' || c == ';')
            .unwrap_or(trimmed.len());
        if end > 0 {
            Some(trimmed[..end].to_string())
        } else {
            None
        }
    }
}

/// 解析 CSV 行，处理引号和分隔符
fn parse_csv_line(line: &str, delimiter: char, quote_char: char) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current_field = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == quote_char {
            if in_quotes {
                // 检查是否是转义的引号（两个连续引号）
                if chars.peek() == Some(&quote_char) {
                    chars.next();
                    current_field.push(quote_char);
                } else {
                    in_quotes = false;
                }
            } else {
                in_quotes = true;
            }
        } else if ch == delimiter && !in_quotes {
            fields.push(current_field.trim().to_string());
            current_field.clear();
        } else {
            current_field.push(ch);
        }
    }

    // 添加最后一个字段
    fields.push(current_field.trim().to_string());

    fields
}

/// 将 Arrow 数据类型转换为字符串表示
fn arrow_type_to_string(data_type: &ArrowDataType) -> String {
    match data_type {
        ArrowDataType::Null => "null".to_string(),
        ArrowDataType::Boolean => "boolean".to_string(),
        ArrowDataType::Int8 | ArrowDataType::Int16 | ArrowDataType::Int32 | ArrowDataType::Int64 => "integer".to_string(),
        ArrowDataType::UInt8 | ArrowDataType::UInt16 | ArrowDataType::UInt32 | ArrowDataType::UInt64 => "integer".to_string(),
        ArrowDataType::Float16 | ArrowDataType::Float32 | ArrowDataType::Float64 => "float".to_string(),
        ArrowDataType::Decimal128(_, _) | ArrowDataType::Decimal256(_, _) => "decimal".to_string(),
        ArrowDataType::Utf8 | ArrowDataType::LargeUtf8 => "string".to_string(),
        ArrowDataType::Binary | ArrowDataType::LargeBinary | ArrowDataType::FixedSizeBinary(_) => "binary".to_string(),
        ArrowDataType::Date32 | ArrowDataType::Date64 => "date".to_string(),
        ArrowDataType::Time32(_) | ArrowDataType::Time64(_) => "time".to_string(),
        ArrowDataType::Timestamp(_, _) => "datetime".to_string(),
        ArrowDataType::Duration(_) => "duration".to_string(),
        ArrowDataType::Interval(_) => "interval".to_string(),
        ArrowDataType::List(_) | ArrowDataType::LargeList(_) | ArrowDataType::FixedSizeList(_, _) => "array".to_string(),
        ArrowDataType::Struct(_) => "struct".to_string(),
        ArrowDataType::Map(_, _) => "map".to_string(),
        ArrowDataType::Dictionary(_, _) => "dictionary".to_string(),
        _ => format!("{:?}", data_type),
    }
}

/// 将 Arrow Array 的某个位置的值转换为 JSON 值
fn array_value_to_json(array: &dyn Array, row_idx: usize) -> serde_json::Value {
    use datafusion::arrow::array::*;

    if array.is_null(row_idx) {
        return serde_json::Value::Null;
    }

    // 根据数据类型进行转换
    match array.data_type() {
        ArrowDataType::Boolean => {
            let arr = array.as_any().downcast_ref::<BooleanArray>().unwrap();
            serde_json::Value::Bool(arr.value(row_idx))
        }
        ArrowDataType::Int8 => {
            let arr = array.as_any().downcast_ref::<Int8Array>().unwrap();
            serde_json::Value::Number(arr.value(row_idx).into())
        }
        ArrowDataType::Int16 => {
            let arr = array.as_any().downcast_ref::<Int16Array>().unwrap();
            serde_json::Value::Number(arr.value(row_idx).into())
        }
        ArrowDataType::Int32 => {
            let arr = array.as_any().downcast_ref::<Int32Array>().unwrap();
            serde_json::Value::Number(arr.value(row_idx).into())
        }
        ArrowDataType::Int64 => {
            let arr = array.as_any().downcast_ref::<Int64Array>().unwrap();
            serde_json::Value::Number(arr.value(row_idx).into())
        }
        ArrowDataType::UInt8 => {
            let arr = array.as_any().downcast_ref::<UInt8Array>().unwrap();
            serde_json::Value::Number(arr.value(row_idx).into())
        }
        ArrowDataType::UInt16 => {
            let arr = array.as_any().downcast_ref::<UInt16Array>().unwrap();
            serde_json::Value::Number(arr.value(row_idx).into())
        }
        ArrowDataType::UInt32 => {
            let arr = array.as_any().downcast_ref::<UInt32Array>().unwrap();
            serde_json::Value::Number(arr.value(row_idx).into())
        }
        ArrowDataType::UInt64 => {
            let arr = array.as_any().downcast_ref::<UInt64Array>().unwrap();
            serde_json::Value::Number(arr.value(row_idx).into())
        }
        ArrowDataType::Float32 => {
            let arr = array.as_any().downcast_ref::<Float32Array>().unwrap();
            let val = arr.value(row_idx) as f64;
            serde_json::Number::from_f64(val)
                .map(serde_json::Value::Number)
                .unwrap_or(serde_json::Value::Null)
        }
        ArrowDataType::Float64 => {
            let arr = array.as_any().downcast_ref::<Float64Array>().unwrap();
            let val = arr.value(row_idx);
            serde_json::Number::from_f64(val)
                .map(serde_json::Value::Number)
                .unwrap_or(serde_json::Value::Null)
        }
        ArrowDataType::Utf8 => {
            let arr = array.as_any().downcast_ref::<StringArray>().unwrap();
            serde_json::Value::String(arr.value(row_idx).to_string())
        }
        ArrowDataType::LargeUtf8 => {
            let arr = array.as_any().downcast_ref::<LargeStringArray>().unwrap();
            serde_json::Value::String(arr.value(row_idx).to_string())
        }
        ArrowDataType::Date32 => {
            let arr = array.as_any().downcast_ref::<Date32Array>().unwrap();
            // Date32 存储的是自 1970-01-01 以来的天数
            let days = arr.value(row_idx);
            let date = chrono::NaiveDate::from_num_days_from_ce_opt(days + 719163)
                .map(|d| d.format("%Y-%m-%d").to_string())
                .unwrap_or_else(|| days.to_string());
            serde_json::Value::String(date)
        }
        ArrowDataType::Date64 => {
            let arr = array.as_any().downcast_ref::<Date64Array>().unwrap();
            // Date64 存储的是自 1970-01-01 以来的毫秒数
            let ms = arr.value(row_idx);
            let datetime = chrono::DateTime::from_timestamp_millis(ms)
                .map(|d| d.format("%Y-%m-%d").to_string())
                .unwrap_or_else(|| ms.to_string());
            serde_json::Value::String(datetime)
        }
        ArrowDataType::Timestamp(_, _) => {
            let arr = array.as_any().downcast_ref::<TimestampMicrosecondArray>();
            if let Some(arr) = arr {
                let us = arr.value(row_idx);
                let datetime = chrono::DateTime::from_timestamp_micros(us)
                    .map(|d| d.format("%Y-%m-%d %H:%M:%S").to_string())
                    .unwrap_or_else(|| us.to_string());
                return serde_json::Value::String(datetime);
            }
            // 尝试其他时间戳类型
            let arr = array.as_any().downcast_ref::<TimestampNanosecondArray>();
            if let Some(arr) = arr {
                let ns = arr.value(row_idx);
                let datetime = chrono::DateTime::from_timestamp_nanos(ns)
                    .format("%Y-%m-%d %H:%M:%S")
                    .to_string();
                return serde_json::Value::String(datetime);
            }
            serde_json::Value::String(format!("{:?}", array))
        }
        ArrowDataType::Decimal128(_, scale) => {
            let arr = array.as_any().downcast_ref::<Decimal128Array>().unwrap();
            let val = arr.value(row_idx);
            // 转换为浮点数（考虑小数位数）
            let divisor = 10_i128.pow(*scale as u32);
            let float_val = (val as f64) / (divisor as f64);
            serde_json::Number::from_f64(float_val)
                .map(serde_json::Value::Number)
                .unwrap_or(serde_json::Value::String(val.to_string()))
        }
        _ => {
            // 其他类型尝试转换为字符串
            serde_json::Value::String(format!("{:?}", array.as_any()))
        }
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
