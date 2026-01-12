//! 多格式导出器
//!
//! 支持 PDF、Excel、CSV、HTML 等多种格式导出

use async_trait::async_trait;
use std::collections::HashMap;

use crate::models::{ExportFormat, PageSettings};

/// 导出错误
#[derive(Debug, thiserror::Error)]
pub enum ExportError {
    #[error("渲染错误: {0}")]
    RenderError(String),
    #[error("模板错误: {0}")]
    TemplateError(String),
    #[error("数据错误: {0}")]
    DataError(String),
    #[error("IO 错误: {0}")]
    IoError(#[from] std::io::Error),
    #[error("不支持的格式: {0}")]
    UnsupportedFormat(String),
}

/// 导出上下文
pub struct ExportContext {
    /// 报表 ID
    pub report_id: String,
    /// 报表名称
    pub report_name: String,
    /// 导出格式
    pub format: ExportFormat,
    /// 数据（可以是任何 JSON 结构）
    pub data: serde_json::Value,
    /// 参数
    pub parameters: HashMap<String, serde_json::Value>,
    /// 页面设置（可选）
    pub page_settings: Option<PageSettings>,
}

/// 报表数据
#[derive(Debug, Clone)]
pub struct ReportData {
    /// 数据集
    pub datasets: Vec<DataSet>,
    /// 图表图片（Base64）
    pub chart_images: HashMap<String, String>,
    /// 元数据
    pub metadata: ReportMetadata,
}

/// 数据集
#[derive(Debug, Clone)]
pub struct DataSet {
    pub name: String,
    pub columns: Vec<ColumnDef>,
    pub rows: Vec<Vec<serde_json::Value>>,
}

/// 列定义
#[derive(Debug, Clone)]
pub struct ColumnDef {
    pub name: String,
    pub label: String,
    pub data_type: String,
    pub format: Option<String>,
}

/// 报表元数据
#[derive(Debug, Clone)]
pub struct ReportMetadata {
    pub generated_at: chrono::DateTime<chrono::Utc>,
    pub generated_by: String,
    pub report_name: String,
    pub time_range: Option<String>,
}

/// 导出结果
#[derive(Debug, Clone)]
pub struct ExportResult {
    /// 文件内容
    pub content: Vec<u8>,
    /// MIME 类型
    pub content_type: String,
    /// 文件扩展名
    pub extension: String,
    /// 文件名建议
    pub filename: String,
    /// 文件大小
    pub size: usize,
    /// 导出格式
    pub format: ExportFormat,
    /// 生成时间
    pub generated_at: chrono::DateTime<chrono::Utc>,
}

/// 导出器 trait
#[async_trait]
pub trait Exporter: Send + Sync {
    /// 导出报表
    async fn export(&self, context: &ExportContext) -> Result<ExportResult, ExportError>;

    /// 获取支持的格式
    fn supported_format(&self) -> ExportFormat;

    /// 获取 MIME 类型
    fn content_type(&self) -> &str;

    /// 获取文件扩展名
    fn extension(&self) -> &str;
}

/// PDF 导出器
pub struct PdfExporter {
    /// 是否使用 headless Chrome
    use_chrome: bool,
}

impl PdfExporter {
    pub fn new() -> Self {
        Self { use_chrome: true }
    }

    /// 使用 HTML 模板渲染 PDF
    async fn render_from_html(&self, html: &str, settings: &PageSettings) -> Result<Vec<u8>, ExportError> {
        // TODO: 集成 headless Chrome 或 wkhtmltopdf
        // 这里返回占位符
        let _ = (html, settings);
        Err(ExportError::RenderError("PDF 渲染尚未实现".to_string()))
    }
}

impl Default for PdfExporter {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Exporter for PdfExporter {
    async fn export(&self, context: &ExportContext) -> Result<ExportResult, ExportError> {
        let html = generate_html_from_context(context)?;

        let page_settings = context
            .page_settings
            .clone()
            .unwrap_or_else(|| PageSettings {
                paper_size: crate::models::PaperSize::A4,
                orientation: crate::models::Orientation::Portrait,
                margins: crate::models::Margins::default(),
                header: None,
                footer: None,
            });

        let content = self.render_from_html(&html, &page_settings).await?;

        let size = content.len();
        Ok(ExportResult {
            content,
            content_type: self.content_type().to_string(),
            extension: self.extension().to_string(),
            filename: format!("{}.pdf", context.report_name),
            size,
            format: self.supported_format(),
            generated_at: chrono::Utc::now(),
        })
    }

    fn supported_format(&self) -> ExportFormat {
        ExportFormat::Pdf
    }

    fn content_type(&self) -> &str {
        "application/pdf"
    }

    fn extension(&self) -> &str {
        "pdf"
    }
}

/// Excel 导出器
pub struct ExcelExporter;

impl ExcelExporter {
    pub fn new() -> Self {
        Self
    }
}

impl Default for ExcelExporter {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Exporter for ExcelExporter {
    async fn export(&self, context: &ExportContext) -> Result<ExportResult, ExportError> {
        // TODO: 使用 rust_xlsxwriter 或类似库生成 Excel
        let mut content = Vec::new();

        // 生成简单的 Excel XML（占位符实现）
        content.extend_from_slice(b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
        content.extend_from_slice(b"<Workbook>\n");

        // 从 JSON 数据中提取行和列
        if let Some(columns) = context.data.get("columns").and_then(|v| v.as_array()) {
            if let Some(rows) = context.data.get("rows").and_then(|v| v.as_array()) {
                content.extend_from_slice(format!("<Worksheet ss:Name=\"{}\">\n", context.report_name).as_bytes());
                content.extend_from_slice(b"<Table>\n");

                // 表头
                content.extend_from_slice(b"<Row>\n");
                for col in columns {
                    let col_name = col.as_str().unwrap_or("");
                    content.extend_from_slice(format!("<Cell><Data ss:Type=\"String\">{}</Data></Cell>\n", col_name).as_bytes());
                }
                content.extend_from_slice(b"</Row>\n");

                // 数据行
                for row in rows {
                    content.extend_from_slice(b"<Row>\n");
                    if let Some(row_arr) = row.as_array() {
                        for value in row_arr {
                            let cell_value = match value {
                                serde_json::Value::String(s) => s.clone(),
                                serde_json::Value::Number(n) => n.to_string(),
                                serde_json::Value::Bool(b) => b.to_string(),
                                serde_json::Value::Null => String::new(),
                                _ => value.to_string(),
                            };
                            content.extend_from_slice(format!("<Cell><Data ss:Type=\"String\">{}</Data></Cell>\n", cell_value).as_bytes());
                        }
                    }
                    content.extend_from_slice(b"</Row>\n");
                }

                content.extend_from_slice(b"</Table>\n");
                content.extend_from_slice(b"</Worksheet>\n");
            }
        }

        content.extend_from_slice(b"</Workbook>\n");

        let size = content.len();
        Ok(ExportResult {
            content,
            content_type: self.content_type().to_string(),
            extension: self.extension().to_string(),
            filename: format!("{}.xlsx", context.report_name),
            size,
            format: self.supported_format(),
            generated_at: chrono::Utc::now(),
        })
    }

    fn supported_format(&self) -> ExportFormat {
        ExportFormat::Excel
    }

    fn content_type(&self) -> &str {
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
    }

    fn extension(&self) -> &str {
        "xlsx"
    }
}

/// CSV 导出器
pub struct CsvExporter {
    delimiter: u8,
}

impl CsvExporter {
    pub fn new() -> Self {
        Self { delimiter: b',' }
    }

    pub fn with_delimiter(delimiter: u8) -> Self {
        Self { delimiter }
    }
}

impl Default for CsvExporter {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Exporter for CsvExporter {
    async fn export(&self, context: &ExportContext) -> Result<ExportResult, ExportError> {
        let mut content = Vec::new();
        let delimiter = self.delimiter as char;

        // 从 JSON 数据中提取列和行
        if let Some(columns) = context.data.get("columns").and_then(|v| v.as_array()) {
            // 表头
            let headers: Vec<String> = columns
                .iter()
                .map(|c| c.as_str().unwrap_or("").to_string())
                .collect();
            content.extend_from_slice(headers.join(&delimiter.to_string()).as_bytes());
            content.push(b'\n');

            // 数据行
            if let Some(rows) = context.data.get("rows").and_then(|v| v.as_array()) {
                for row in rows {
                    if let Some(row_arr) = row.as_array() {
                        let values: Vec<String> = row_arr
                            .iter()
                            .map(|v| {
                                let s = match v {
                                    serde_json::Value::String(s) => s.clone(),
                                    serde_json::Value::Number(n) => n.to_string(),
                                    serde_json::Value::Bool(b) => b.to_string(),
                                    serde_json::Value::Null => String::new(),
                                    _ => v.to_string(),
                                };
                                // 处理包含分隔符或换行的值
                                if s.contains(delimiter) || s.contains('\n') || s.contains('"') {
                                    format!("\"{}\"", s.replace('"', "\"\""))
                                } else {
                                    s
                                }
                            })
                            .collect();
                        content.extend_from_slice(values.join(&delimiter.to_string()).as_bytes());
                        content.push(b'\n');
                    }
                }
            }
        }

        let size = content.len();
        Ok(ExportResult {
            content,
            content_type: self.content_type().to_string(),
            extension: self.extension().to_string(),
            filename: format!("{}.csv", context.report_name),
            size,
            format: self.supported_format(),
            generated_at: chrono::Utc::now(),
        })
    }

    fn supported_format(&self) -> ExportFormat {
        ExportFormat::Csv
    }

    fn content_type(&self) -> &str {
        "text/csv"
    }

    fn extension(&self) -> &str {
        "csv"
    }
}

/// HTML 导出器
pub struct HtmlExporter;

impl HtmlExporter {
    pub fn new() -> Self {
        Self
    }
}

impl Default for HtmlExporter {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Exporter for HtmlExporter {
    async fn export(&self, context: &ExportContext) -> Result<ExportResult, ExportError> {
        let html = generate_html_from_context(context)?;
        let content = html.into_bytes();
        let size = content.len();

        Ok(ExportResult {
            content,
            content_type: self.content_type().to_string(),
            extension: self.extension().to_string(),
            filename: format!("{}.html", context.report_name),
            size,
            format: self.supported_format(),
            generated_at: chrono::Utc::now(),
        })
    }

    fn supported_format(&self) -> ExportFormat {
        ExportFormat::Html
    }

    fn content_type(&self) -> &str {
        "text/html"
    }

    fn extension(&self) -> &str {
        "html"
    }
}

/// 从上下文生成 HTML 报表
fn generate_html_from_context(context: &ExportContext) -> Result<String, ExportError> {
    let mut html = String::new();

    html.push_str("<!DOCTYPE html>\n<html>\n<head>\n");
    html.push_str("<meta charset=\"UTF-8\">\n");
    html.push_str(&format!("<title>{}</title>\n", context.report_name));
    html.push_str("<style>\n");
    html.push_str("body { font-family: Arial, sans-serif; margin: 20px; }\n");
    html.push_str("h1 { color: #333; }\n");
    html.push_str("table { border-collapse: collapse; width: 100%; margin: 20px 0; }\n");
    html.push_str("th, td { border: 1px solid #ddd; padding: 8px; text-align: left; }\n");
    html.push_str("th { background-color: #4CAF50; color: white; }\n");
    html.push_str("tr:nth-child(even) { background-color: #f2f2f2; }\n");
    html.push_str(".metadata { color: #666; font-size: 12px; margin-bottom: 20px; }\n");
    html.push_str(".chart-container { margin: 20px 0; }\n");
    html.push_str("</style>\n");
    html.push_str("</head>\n<body>\n");

    // 标题
    html.push_str(&format!("<h1>{}</h1>\n", context.report_name));

    // 元数据
    html.push_str("<div class=\"metadata\">\n");
    html.push_str(&format!(
        "<p>生成时间: {}</p>\n",
        chrono::Utc::now().format("%Y-%m-%d %H:%M:%S")
    ));
    html.push_str("</div>\n");

    // 数据表格（从 JSON 数据中提取）
    if let Some(columns) = context.data.get("columns").and_then(|v| v.as_array()) {
        html.push_str(&format!("<h2>{}</h2>\n", context.report_name));
        html.push_str("<table>\n<thead>\n<tr>\n");

        for col in columns {
            let col_name = col.as_str().unwrap_or("");
            html.push_str(&format!("<th>{}</th>\n", html_escape(col_name)));
        }

        html.push_str("</tr>\n</thead>\n<tbody>\n");

        if let Some(rows) = context.data.get("rows").and_then(|v| v.as_array()) {
            for row in rows {
                html.push_str("<tr>\n");
                if let Some(row_arr) = row.as_array() {
                    for value in row_arr {
                        let cell_value = match value {
                            serde_json::Value::String(s) => s.clone(),
                            serde_json::Value::Number(n) => n.to_string(),
                            serde_json::Value::Bool(b) => b.to_string(),
                            serde_json::Value::Null => String::new(),
                            _ => value.to_string(),
                        };
                        html.push_str(&format!("<td>{}</td>\n", html_escape(&cell_value)));
                    }
                }
                html.push_str("</tr>\n");
            }
        }

        html.push_str("</tbody>\n</table>\n");
    }

    html.push_str("</body>\n</html>");

    Ok(html)
}

/// HTML 转义
fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// 导出器工厂
pub struct ExporterFactory;

impl ExporterFactory {
    /// 根据格式创建导出器
    pub fn create(format: &ExportFormat) -> Result<Box<dyn Exporter>, ExportError> {
        match format {
            ExportFormat::Pdf => Ok(Box::new(PdfExporter::new())),
            ExportFormat::Excel => Ok(Box::new(ExcelExporter::new())),
            ExportFormat::Csv => Ok(Box::new(CsvExporter::new())),
            ExportFormat::Html => Ok(Box::new(HtmlExporter::new())),
            _ => Err(ExportError::UnsupportedFormat(format!("{:?}", format))),
        }
    }
}

/// 导出器注册表
///
/// 管理和查找不同格式的导出器
pub struct ExporterRegistry {
    exporters: HashMap<ExportFormat, Box<dyn Exporter>>,
}

impl ExporterRegistry {
    /// 创建新的导出器注册表
    pub fn new() -> Self {
        Self {
            exporters: HashMap::new(),
        }
    }

    /// 注册导出器
    pub fn register(&mut self, exporter: Box<dyn Exporter>) {
        let format = exporter.supported_format();
        self.exporters.insert(format, exporter);
    }

    /// 获取导出器
    pub fn get_exporter(&self, format: &ExportFormat) -> Option<&dyn Exporter> {
        self.exporters.get(format).map(|e| e.as_ref())
    }

    /// 检查是否支持该格式
    pub fn supports(&self, format: &ExportFormat) -> bool {
        self.exporters.contains_key(format)
    }

    /// 获取所有支持的格式
    pub fn supported_formats(&self) -> Vec<ExportFormat> {
        self.exporters.keys().cloned().collect()
    }
}

impl Default for ExporterRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// 创建默认的导出器注册表
///
/// 包含所有内置导出器：PDF、Excel、CSV、HTML
pub fn create_default_registry() -> ExporterRegistry {
    let mut registry = ExporterRegistry::new();
    registry.register(Box::new(PdfExporter::new()));
    registry.register(Box::new(ExcelExporter::new()));
    registry.register(Box::new(CsvExporter::new()));
    registry.register(Box::new(HtmlExporter::new()));
    registry
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_csv_export() {
        let context = create_test_context();
        let exporter = CsvExporter::new();

        let rt = tokio::runtime::Runtime::new().unwrap();
        let result = rt.block_on(exporter.export(&context)).unwrap();

        let content = String::from_utf8(result.content).unwrap();
        assert!(content.contains("Name"));
        assert!(content.contains("Value"));
    }

    #[test]
    fn test_html_export() {
        let context = create_test_context();
        let exporter = HtmlExporter::new();

        let rt = tokio::runtime::Runtime::new().unwrap();
        let result = rt.block_on(exporter.export(&context)).unwrap();

        let content = String::from_utf8(result.content).unwrap();
        assert!(content.contains("<html>"));
        assert!(content.contains("<table>"));
    }

    fn create_test_context() -> ExportContext {
        ExportContext {
            report_id: "test".to_string(),
            report_name: "Test Report".to_string(),
            format: ExportFormat::Csv,
            data: serde_json::json!({
                "columns": ["Name", "Value"],
                "rows": [
                    ["Item 1", 100],
                    ["Item 2", 200]
                ]
            }),
            parameters: HashMap::new(),
            page_settings: None,
        }
    }
}
