//! 报表数据模型
//!
//! 定义报表、模板、调度、订阅等核心数据结构

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 报表定义
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Report {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub tenant_id: String,
    pub template_id: Option<String>,
    pub dashboard_id: Option<String>,
    pub report_type: ReportType,
    pub config: ReportConfig,
    pub schedule: Option<ScheduleConfig>,
    pub distribution: Option<DistributionConfig>,
    pub status: ReportStatus,
    pub created_by: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// 报表类型
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReportType {
    /// 仪表板快照
    DashboardSnapshot,
    /// 数据导出
    DataExport,
    /// 自定义报表
    Custom,
    /// 汇总报表
    Summary,
}

/// 报表状态
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ReportStatus {
    #[default]
    Draft,
    Active,
    Paused,
    Archived,
}

/// 报表配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportConfig {
    /// 导出格式
    pub format: ExportFormat,
    /// 页面设置
    pub page_settings: Option<PageSettings>,
    /// 数据过滤器
    pub filters: Vec<ReportFilter>,
    /// 参数
    pub parameters: HashMap<String, serde_json::Value>,
    /// 包含的组件
    pub included_widgets: Option<Vec<String>>,
    /// 时间范围
    pub time_range: Option<TimeRange>,
}

/// 导出格式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ExportFormat {
    #[default]
    Pdf,
    Excel,
    Csv,
    Html,
    Png,
    Pptx,
}

/// 页面设置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageSettings {
    pub paper_size: PaperSize,
    pub orientation: Orientation,
    pub margins: Margins,
    pub header: Option<HeaderFooter>,
    pub footer: Option<HeaderFooter>,
}

/// 纸张大小
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum PaperSize {
    #[default]
    A4,
    A3,
    Letter,
    Legal,
    Custom { width: f64, height: f64 },
}

/// 页面方向
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Orientation {
    #[default]
    Portrait,
    Landscape,
}

/// 页边距
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Margins {
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub left: f64,
}

impl Default for Margins {
    fn default() -> Self {
        Self {
            top: 20.0,
            right: 15.0,
            bottom: 20.0,
            left: 15.0,
        }
    }
}

/// 页眉页脚
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeaderFooter {
    pub left: Option<String>,
    pub center: Option<String>,
    pub right: Option<String>,
    pub show_page_number: bool,
    pub show_date: bool,
}

/// 报表过滤器
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportFilter {
    pub field_id: String,
    pub operator: FilterOperator,
    pub value: serde_json::Value,
}

/// 过滤运算符
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FilterOperator {
    Equal,
    NotEqual,
    In,
    NotIn,
    GreaterThan,
    GreaterEqual,
    LessThan,
    LessEqual,
    Between,
    Like,
    IsNull,
    IsNotNull,
}

/// 时间范围
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum TimeRange {
    /// 固定范围
    Fixed {
        start: chrono::DateTime<chrono::Utc>,
        end: chrono::DateTime<chrono::Utc>,
    },
    /// 相对范围
    Relative {
        value: i32,
        unit: TimeUnit,
    },
    /// 预设范围
    Preset {
        preset: TimePreset,
    },
}

/// 时间单位
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TimeUnit {
    Hour,
    Day,
    Week,
    Month,
    Quarter,
    Year,
}

/// 预设时间范围
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TimePreset {
    Today,
    Yesterday,
    ThisWeek,
    LastWeek,
    ThisMonth,
    LastMonth,
    ThisQuarter,
    LastQuarter,
    ThisYear,
    LastYear,
}

/// 调度配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleConfig {
    pub enabled: bool,
    pub schedule_type: ScheduleType,
    pub timezone: String,
    pub start_date: Option<chrono::NaiveDate>,
    pub end_date: Option<chrono::NaiveDate>,
    pub next_run: Option<chrono::DateTime<chrono::Utc>>,
}

/// 调度类型
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ScheduleType {
    /// 一次性
    Once {
        run_at: chrono::DateTime<chrono::Utc>,
    },
    /// Cron 表达式
    Cron {
        expression: String,
    },
    /// 每日
    Daily {
        time: chrono::NaiveTime,
    },
    /// 每周
    Weekly {
        days: Vec<Weekday>,
        time: chrono::NaiveTime,
    },
    /// 每月
    Monthly {
        day: u8,
        time: chrono::NaiveTime,
    },
}

/// 星期
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Weekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

/// 分发配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DistributionConfig {
    pub channels: Vec<DistributionChannel>,
    pub on_failure: OnFailure,
    pub retry_count: u32,
}

/// 分发渠道
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DistributionChannel {
    /// 邮件
    Email {
        recipients: Vec<String>,
        cc: Vec<String>,
        bcc: Vec<String>,
        subject: String,
        body: String,
        attach_report: bool,
    },
    /// Webhook
    Webhook {
        url: String,
        method: HttpMethod,
        headers: HashMap<String, String>,
        include_data: bool,
    },
    /// Slack
    Slack {
        channel: String,
        message: String,
        upload_file: bool,
    },
    /// 存储
    Storage {
        path: String,
        filename_template: String,
    },
    /// FTP/SFTP
    Ftp {
        host: String,
        port: u16,
        username: String,
        password_secret: String,
        path: String,
        use_sftp: bool,
    },
}

/// HTTP 方法
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "UPPERCASE")]
pub enum HttpMethod {
    #[default]
    Post,
    Put,
}

/// 失败处理
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum OnFailure {
    #[default]
    Ignore,
    Retry,
    Notify,
    Abort,
}

/// 报表执行记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportExecution {
    pub id: String,
    pub report_id: String,
    pub status: ExecutionStatus,
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,
    pub duration_ms: Option<u64>,
    pub output_path: Option<String>,
    pub output_size: Option<u64>,
    pub error: Option<String>,
    pub triggered_by: ExecutionTrigger,
}

/// 执行状态
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionStatus {
    Pending,
    Running,
    Completed,
    Failed,
    Cancelled,
}

/// 执行触发方式
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionTrigger {
    Manual { user_id: String },
    Scheduled,
    Api,
}

/// 报表模板
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportTemplate {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub tenant_id: String,
    pub template_type: TemplateType,
    pub content: TemplateContent,
    pub parameters: Vec<TemplateParameter>,
    pub is_system: bool,
    pub created_by: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// 模板类型
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TemplateType {
    Html,
    Markdown,
    Excel,
    Custom,
}

/// 模板内容
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateContent {
    pub body: String,
    pub styles: Option<String>,
    pub scripts: Option<String>,
}

/// 模板参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateParameter {
    pub name: String,
    pub label: String,
    pub param_type: ParameterType,
    pub default_value: Option<serde_json::Value>,
    pub required: bool,
    pub options: Option<Vec<ParameterOption>>,
}

/// 参数类型
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParameterType {
    String,
    Number,
    Boolean,
    Date,
    DateRange,
    Select,
    MultiSelect,
}

/// 参数选项
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParameterOption {
    pub value: serde_json::Value,
    pub label: String,
}

/// 订阅
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Subscription {
    pub id: String,
    pub report_id: String,
    pub user_id: String,
    pub channel: SubscriptionChannel,
    pub enabled: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// 订阅渠道
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubscriptionChannel {
    Email,
    InApp,
    Webhook { url: String },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_schedule_config_serialization() {
        let schedule = ScheduleConfig {
            enabled: true,
            schedule_type: ScheduleType::Daily {
                time: chrono::NaiveTime::from_hms_opt(9, 0, 0).unwrap(),
            },
            timezone: "Asia/Shanghai".to_string(),
            start_date: None,
            end_date: None,
            next_run: None,
        };

        let json = serde_json::to_string(&schedule).unwrap();
        assert!(json.contains("daily"));
    }

    #[test]
    fn test_time_range() {
        let relative = TimeRange::Relative {
            value: -7,
            unit: TimeUnit::Day,
        };

        let json = serde_json::to_string(&relative).unwrap();
        assert!(json.contains("relative"));
    }
}
