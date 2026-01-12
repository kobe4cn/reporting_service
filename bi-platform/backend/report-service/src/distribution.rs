//! 报表分发模块
//!
//! 支持多渠道报表分发：邮件、Webhook、Slack、存储、FTP/SFTP

use std::collections::HashMap;
use std::sync::Arc;

use crate::models::{DistributionChannel, DistributionConfig, OnFailure, HttpMethod};
use crate::exporters::ExportResult;

/// 分发错误
#[derive(Debug, thiserror::Error)]
pub enum DistributionError {
    #[error("分发渠道不可用: {0}")]
    ChannelUnavailable(String),
    #[error("分发失败: {0}")]
    DeliveryFailed(String),
    #[error("配置无效: {0}")]
    InvalidConfig(String),
    #[error("网络错误: {0}")]
    NetworkError(String),
    #[error("认证失败: {0}")]
    AuthenticationFailed(String),
    #[error("重试次数已耗尽")]
    RetriesExhausted,
}

/// 分发结果
#[derive(Debug, Clone)]
pub struct DistributionResult {
    pub channel_type: String,
    pub success: bool,
    pub message: Option<String>,
    pub delivered_at: chrono::DateTime<chrono::Utc>,
    pub retry_count: u32,
}

/// 分发上下文
#[derive(Debug, Clone)]
pub struct DistributionContext {
    pub report_id: String,
    pub report_name: String,
    pub execution_id: String,
    pub export_result: ExportResult,
    pub parameters: HashMap<String, serde_json::Value>,
}

/// 分发器 trait
#[async_trait::async_trait]
pub trait Distributor: Send + Sync {
    /// 分发报表
    async fn distribute(
        &self,
        context: &DistributionContext,
        channel: &DistributionChannel,
    ) -> Result<DistributionResult, DistributionError>;

    /// 验证渠道配置
    fn validate_channel(&self, channel: &DistributionChannel) -> Result<(), DistributionError>;

    /// 获取渠道类型名称
    fn channel_type(&self) -> &'static str;
}

/// 邮件分发器
pub struct EmailDistributor {
    smtp_host: String,
    smtp_port: u16,
    username: String,
    password: String,
    from_address: String,
}

impl EmailDistributor {
    pub fn new(
        smtp_host: String,
        smtp_port: u16,
        username: String,
        password: String,
        from_address: String,
    ) -> Self {
        Self {
            smtp_host,
            smtp_port,
            username,
            password,
            from_address,
        }
    }
}

#[async_trait::async_trait]
impl Distributor for EmailDistributor {
    async fn distribute(
        &self,
        context: &DistributionContext,
        channel: &DistributionChannel,
    ) -> Result<DistributionResult, DistributionError> {
        let DistributionChannel::Email {
            recipients,
            cc,
            bcc,
            subject,
            body,
            attach_report,
        } = channel
        else {
            return Err(DistributionError::InvalidConfig(
                "渠道类型不匹配".to_string(),
            ));
        };

        tracing::info!(
            "发送邮件报表 {} 到 {:?}",
            context.report_name,
            recipients
        );

        // TODO: 实际实现需要集成 lettre 或其他邮件库
        // 这里提供模拟实现
        let _ = (
            &self.smtp_host,
            &self.smtp_port,
            &self.username,
            &self.password,
            &self.from_address,
            cc,
            bcc,
            subject,
            body,
            attach_report,
        );

        // 模拟发送延迟
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

        Ok(DistributionResult {
            channel_type: "email".to_string(),
            success: true,
            message: Some(format!("已发送到 {} 个收件人", recipients.len())),
            delivered_at: chrono::Utc::now(),
            retry_count: 0,
        })
    }

    fn validate_channel(&self, channel: &DistributionChannel) -> Result<(), DistributionError> {
        if let DistributionChannel::Email { recipients, .. } = channel {
            if recipients.is_empty() {
                return Err(DistributionError::InvalidConfig(
                    "收件人列表不能为空".to_string(),
                ));
            }

            // 验证邮箱格式
            for email in recipients {
                if !email.contains('@') {
                    return Err(DistributionError::InvalidConfig(format!(
                        "无效的邮箱地址: {}",
                        email
                    )));
                }
            }

            Ok(())
        } else {
            Err(DistributionError::InvalidConfig(
                "渠道类型不匹配".to_string(),
            ))
        }
    }

    fn channel_type(&self) -> &'static str {
        "email"
    }
}

/// Webhook 分发器
pub struct WebhookDistributor {
    http_client: reqwest::Client,
    timeout_seconds: u64,
}

impl WebhookDistributor {
    pub fn new(timeout_seconds: u64) -> Self {
        Self {
            http_client: reqwest::Client::new(),
            timeout_seconds,
        }
    }
}

#[async_trait::async_trait]
impl Distributor for WebhookDistributor {
    async fn distribute(
        &self,
        context: &DistributionContext,
        channel: &DistributionChannel,
    ) -> Result<DistributionResult, DistributionError> {
        let DistributionChannel::Webhook {
            url,
            method,
            headers,
            include_data,
        } = channel
        else {
            return Err(DistributionError::InvalidConfig(
                "渠道类型不匹配".to_string(),
            ));
        };

        tracing::info!("发送 Webhook 到 {}", url);

        // 构建请求体
        let payload = serde_json::json!({
            "report_id": context.report_id,
            "report_name": context.report_name,
            "execution_id": context.execution_id,
            "format": format!("{:?}", context.export_result.format),
            "file_size": context.export_result.size,
            "generated_at": context.export_result.generated_at,
            "data": if *include_data {
                Some(&context.export_result.content)
            } else {
                None
            }
        });

        let mut request = match method {
            HttpMethod::Post => self.http_client.post(url),
            HttpMethod::Put => self.http_client.put(url),
        };

        // 添加自定义 headers
        for (key, value) in headers {
            request = request.header(key.as_str(), value.as_str());
        }

        request = request
            .header("Content-Type", "application/json")
            .timeout(std::time::Duration::from_secs(self.timeout_seconds))
            .json(&payload);

        match request.send().await {
            Ok(response) => {
                let status = response.status();
                if status.is_success() {
                    Ok(DistributionResult {
                        channel_type: "webhook".to_string(),
                        success: true,
                        message: Some(format!("HTTP {}", status.as_u16())),
                        delivered_at: chrono::Utc::now(),
                        retry_count: 0,
                    })
                } else {
                    Err(DistributionError::DeliveryFailed(format!(
                        "HTTP {} - {}",
                        status.as_u16(),
                        status.canonical_reason().unwrap_or("Unknown")
                    )))
                }
            }
            Err(e) => Err(DistributionError::NetworkError(e.to_string())),
        }
    }

    fn validate_channel(&self, channel: &DistributionChannel) -> Result<(), DistributionError> {
        if let DistributionChannel::Webhook { url, .. } = channel {
            if url.is_empty() {
                return Err(DistributionError::InvalidConfig(
                    "Webhook URL 不能为空".to_string(),
                ));
            }

            if !url.starts_with("http://") && !url.starts_with("https://") {
                return Err(DistributionError::InvalidConfig(
                    "Webhook URL 必须以 http:// 或 https:// 开头".to_string(),
                ));
            }

            Ok(())
        } else {
            Err(DistributionError::InvalidConfig(
                "渠道类型不匹配".to_string(),
            ))
        }
    }

    fn channel_type(&self) -> &'static str {
        "webhook"
    }
}

/// Slack 分发器
pub struct SlackDistributor {
    http_client: reqwest::Client,
    bot_token: String,
}

impl SlackDistributor {
    pub fn new(bot_token: String) -> Self {
        Self {
            http_client: reqwest::Client::new(),
            bot_token,
        }
    }
}

#[async_trait::async_trait]
impl Distributor for SlackDistributor {
    async fn distribute(
        &self,
        context: &DistributionContext,
        channel: &DistributionChannel,
    ) -> Result<DistributionResult, DistributionError> {
        let DistributionChannel::Slack {
            channel: slack_channel,
            message,
            upload_file,
        } = channel
        else {
            return Err(DistributionError::InvalidConfig(
                "渠道类型不匹配".to_string(),
            ));
        };

        tracing::info!("发送 Slack 消息到 {}", slack_channel);

        // 替换消息中的变量
        let formatted_message = message
            .replace("{report_name}", &context.report_name)
            .replace("{execution_id}", &context.execution_id);

        // 发送消息
        let message_payload = serde_json::json!({
            "channel": slack_channel,
            "text": formatted_message,
            "blocks": [
                {
                    "type": "section",
                    "text": {
                        "type": "mrkdwn",
                        "text": formatted_message
                    }
                },
                {
                    "type": "context",
                    "elements": [
                        {
                            "type": "mrkdwn",
                            "text": format!(
                                "*报表:* {} | *格式:* {:?} | *大小:* {} bytes",
                                context.report_name,
                                context.export_result.format,
                                context.export_result.size
                            )
                        }
                    ]
                }
            ]
        });

        let response = self
            .http_client
            .post("https://slack.com/api/chat.postMessage")
            .header("Authorization", format!("Bearer {}", self.bot_token))
            .header("Content-Type", "application/json")
            .json(&message_payload)
            .send()
            .await
            .map_err(|e| DistributionError::NetworkError(e.to_string()))?;

        if !response.status().is_success() {
            return Err(DistributionError::DeliveryFailed(format!(
                "Slack API 返回 {}",
                response.status()
            )));
        }

        // 如果需要上传文件
        if *upload_file {
            // TODO: 实现文件上传到 Slack
            tracing::info!("上传文件到 Slack (待实现)");
        }

        Ok(DistributionResult {
            channel_type: "slack".to_string(),
            success: true,
            message: Some(format!("已发送到 {}", slack_channel)),
            delivered_at: chrono::Utc::now(),
            retry_count: 0,
        })
    }

    fn validate_channel(&self, channel: &DistributionChannel) -> Result<(), DistributionError> {
        if let DistributionChannel::Slack { channel: ch, .. } = channel {
            if ch.is_empty() {
                return Err(DistributionError::InvalidConfig(
                    "Slack 频道不能为空".to_string(),
                ));
            }
            Ok(())
        } else {
            Err(DistributionError::InvalidConfig(
                "渠道类型不匹配".to_string(),
            ))
        }
    }

    fn channel_type(&self) -> &'static str {
        "slack"
    }
}

/// 存储分发器
pub struct StorageDistributor {
    base_path: std::path::PathBuf,
}

impl StorageDistributor {
    pub fn new(base_path: impl Into<std::path::PathBuf>) -> Self {
        Self {
            base_path: base_path.into(),
        }
    }
}

#[async_trait::async_trait]
impl Distributor for StorageDistributor {
    async fn distribute(
        &self,
        context: &DistributionContext,
        channel: &DistributionChannel,
    ) -> Result<DistributionResult, DistributionError> {
        let DistributionChannel::Storage {
            path,
            filename_template,
        } = channel
        else {
            return Err(DistributionError::InvalidConfig(
                "渠道类型不匹配".to_string(),
            ));
        };

        // 生成文件名
        let now = chrono::Utc::now();
        let filename = filename_template
            .replace("{report_id}", &context.report_id)
            .replace("{report_name}", &context.report_name)
            .replace("{execution_id}", &context.execution_id)
            .replace("{date}", &now.format("%Y-%m-%d").to_string())
            .replace("{datetime}", &now.format("%Y%m%d_%H%M%S").to_string())
            .replace(
                "{format}",
                &format!("{:?}", context.export_result.format).to_lowercase(),
            );

        let full_path = self.base_path.join(path).join(&filename);

        tracing::info!("保存报表到 {:?}", full_path);

        // 确保目录存在
        if let Some(parent) = full_path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| DistributionError::DeliveryFailed(format!("创建目录失败: {}", e)))?;
        }

        // 写入文件
        tokio::fs::write(&full_path, &context.export_result.content)
            .await
            .map_err(|e| DistributionError::DeliveryFailed(format!("写入文件失败: {}", e)))?;

        Ok(DistributionResult {
            channel_type: "storage".to_string(),
            success: true,
            message: Some(format!("已保存到 {:?}", full_path)),
            delivered_at: chrono::Utc::now(),
            retry_count: 0,
        })
    }

    fn validate_channel(&self, channel: &DistributionChannel) -> Result<(), DistributionError> {
        if let DistributionChannel::Storage {
            filename_template, ..
        } = channel
        {
            if filename_template.is_empty() {
                return Err(DistributionError::InvalidConfig(
                    "文件名模板不能为空".to_string(),
                ));
            }
            Ok(())
        } else {
            Err(DistributionError::InvalidConfig(
                "渠道类型不匹配".to_string(),
            ))
        }
    }

    fn channel_type(&self) -> &'static str {
        "storage"
    }
}

/// FTP/SFTP 分发器
pub struct FtpDistributor {
    // 连接池等配置
}

impl FtpDistributor {
    pub fn new() -> Self {
        Self {}
    }
}

impl Default for FtpDistributor {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl Distributor for FtpDistributor {
    async fn distribute(
        &self,
        context: &DistributionContext,
        channel: &DistributionChannel,
    ) -> Result<DistributionResult, DistributionError> {
        let DistributionChannel::Ftp {
            host,
            port,
            username,
            password_secret,
            path,
            use_sftp,
        } = channel
        else {
            return Err(DistributionError::InvalidConfig(
                "渠道类型不匹配".to_string(),
            ));
        };

        let protocol = if *use_sftp { "SFTP" } else { "FTP" };
        tracing::info!("上传报表到 {} {}:{}", protocol, host, port);

        // TODO: 实际实现需要集成 FTP/SFTP 库
        // 这里提供模拟实现
        let _ = (username, password_secret, path);

        // 模拟上传延迟
        tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;

        Ok(DistributionResult {
            channel_type: protocol.to_lowercase(),
            success: true,
            message: Some(format!(
                "已上传到 {}:{}/{}",
                host, port, context.report_name
            )),
            delivered_at: chrono::Utc::now(),
            retry_count: 0,
        })
    }

    fn validate_channel(&self, channel: &DistributionChannel) -> Result<(), DistributionError> {
        if let DistributionChannel::Ftp {
            host,
            username,
            password_secret,
            ..
        } = channel
        {
            if host.is_empty() {
                return Err(DistributionError::InvalidConfig(
                    "FTP 主机不能为空".to_string(),
                ));
            }
            if username.is_empty() {
                return Err(DistributionError::InvalidConfig(
                    "FTP 用户名不能为空".to_string(),
                ));
            }
            if password_secret.is_empty() {
                return Err(DistributionError::InvalidConfig(
                    "FTP 密码密钥不能为空".to_string(),
                ));
            }
            Ok(())
        } else {
            Err(DistributionError::InvalidConfig(
                "渠道类型不匹配".to_string(),
            ))
        }
    }

    fn channel_type(&self) -> &'static str {
        "ftp"
    }
}

/// 分发管理器
///
/// 统一管理所有分发渠道，支持重试和并行分发
pub struct DistributionManager {
    distributors: HashMap<String, Arc<dyn Distributor>>,
}

impl DistributionManager {
    pub fn new() -> Self {
        Self {
            distributors: HashMap::new(),
        }
    }

    /// 注册分发器
    pub fn register(&mut self, distributor: Arc<dyn Distributor>) {
        self.distributors
            .insert(distributor.channel_type().to_string(), distributor);
    }

    /// 获取分发器
    pub fn get_distributor(&self, channel: &DistributionChannel) -> Option<&Arc<dyn Distributor>> {
        let channel_type = match channel {
            DistributionChannel::Email { .. } => "email",
            DistributionChannel::Webhook { .. } => "webhook",
            DistributionChannel::Slack { .. } => "slack",
            DistributionChannel::Storage { .. } => "storage",
            DistributionChannel::Ftp { .. } => "ftp",
        };
        self.distributors.get(channel_type)
    }

    /// 执行分发
    ///
    /// 根据配置分发到所有渠道，支持重试和失败处理
    pub async fn distribute(
        &self,
        context: &DistributionContext,
        config: &DistributionConfig,
    ) -> Vec<DistributionResult> {
        let mut results = Vec::new();

        for channel in &config.channels {
            let result = self
                .distribute_to_channel(context, channel, config.retry_count, &config.on_failure)
                .await;

            results.push(result);

            // 如果配置为失败时中止，则停止后续分发
            if let OnFailure::Abort = config.on_failure {
                if let Some(last) = results.last() {
                    if !last.success {
                        tracing::warn!("分发失败，根据配置中止后续分发");
                        break;
                    }
                }
            }
        }

        results
    }

    /// 分发到单个渠道
    async fn distribute_to_channel(
        &self,
        context: &DistributionContext,
        channel: &DistributionChannel,
        retry_count: u32,
        on_failure: &OnFailure,
    ) -> DistributionResult {
        let distributor = match self.get_distributor(channel) {
            Some(d) => d,
            None => {
                return DistributionResult {
                    channel_type: "unknown".to_string(),
                    success: false,
                    message: Some("未找到对应的分发器".to_string()),
                    delivered_at: chrono::Utc::now(),
                    retry_count: 0,
                };
            }
        };

        // 验证渠道配置
        if let Err(e) = distributor.validate_channel(channel) {
            return DistributionResult {
                channel_type: distributor.channel_type().to_string(),
                success: false,
                message: Some(format!("配置验证失败: {}", e)),
                delivered_at: chrono::Utc::now(),
                retry_count: 0,
            };
        }

        // 执行分发，支持重试
        let mut attempts = 0;
        let max_attempts = match on_failure {
            OnFailure::Retry => retry_count + 1,
            _ => 1,
        };

        loop {
            attempts += 1;

            match distributor.distribute(context, channel).await {
                Ok(mut result) => {
                    result.retry_count = attempts - 1;
                    return result;
                }
                Err(e) => {
                    if attempts >= max_attempts {
                        return DistributionResult {
                            channel_type: distributor.channel_type().to_string(),
                            success: false,
                            message: Some(format!("分发失败: {}", e)),
                            delivered_at: chrono::Utc::now(),
                            retry_count: attempts - 1,
                        };
                    }

                    tracing::warn!(
                        "分发失败 (尝试 {}/{}): {}",
                        attempts,
                        max_attempts,
                        e
                    );

                    // 指数退避重试
                    let delay = std::time::Duration::from_secs(2_u64.pow(attempts - 1));
                    tokio::time::sleep(delay).await;
                }
            }
        }
    }

    /// 并行分发到所有渠道
    pub async fn distribute_parallel(
        &self,
        context: &DistributionContext,
        config: &DistributionConfig,
    ) -> Vec<DistributionResult> {
        let futures: Vec<_> = config
            .channels
            .iter()
            .map(|channel| {
                self.distribute_to_channel(context, channel, config.retry_count, &config.on_failure)
            })
            .collect();

        futures::future::join_all(futures).await
    }
}

impl Default for DistributionManager {
    fn default() -> Self {
        Self::new()
    }
}

/// 创建默认的分发管理器
pub fn create_default_manager() -> DistributionManager {
    let mut manager = DistributionManager::new();

    // 注册默认分发器
    // 实际使用时需要从配置中读取这些参数
    manager.register(Arc::new(EmailDistributor::new(
        "smtp.example.com".to_string(),
        587,
        "user".to_string(),
        "password".to_string(),
        "noreply@example.com".to_string(),
    )));

    manager.register(Arc::new(WebhookDistributor::new(30)));
    manager.register(Arc::new(SlackDistributor::new("xoxb-token".to_string())));
    manager.register(Arc::new(StorageDistributor::new("/var/reports")));
    manager.register(Arc::new(FtpDistributor::new()));

    manager
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_storage_distributor() {
        let temp_dir = std::env::temp_dir();
        let distributor = StorageDistributor::new(&temp_dir);

        let context = DistributionContext {
            report_id: "report_1".to_string(),
            report_name: "Test Report".to_string(),
            execution_id: "exec_1".to_string(),
            export_result: ExportResult {
                content: b"test,data\n1,2".to_vec(),
                content_type: "text/csv".to_string(),
                extension: "csv".to_string(),
                filename: "test.csv".to_string(),
                size: 14,
                format: crate::models::ExportFormat::Csv,
                generated_at: chrono::Utc::now(),
            },
            parameters: HashMap::new(),
        };

        let channel = DistributionChannel::Storage {
            path: "test_reports".to_string(),
            filename_template: "{report_name}_{datetime}.{format}".to_string(),
        };

        let result = distributor.distribute(&context, &channel).await;
        assert!(result.is_ok());
    }

    #[test]
    fn test_email_validation() {
        let distributor = EmailDistributor::new(
            "smtp.example.com".to_string(),
            587,
            "user".to_string(),
            "password".to_string(),
            "from@example.com".to_string(),
        );

        // 有效的邮件配置
        let valid_channel = DistributionChannel::Email {
            recipients: vec!["test@example.com".to_string()],
            cc: vec![],
            bcc: vec![],
            subject: "Test".to_string(),
            body: "Test body".to_string(),
            attach_report: true,
        };
        assert!(distributor.validate_channel(&valid_channel).is_ok());

        // 空收件人列表
        let invalid_channel = DistributionChannel::Email {
            recipients: vec![],
            cc: vec![],
            bcc: vec![],
            subject: "Test".to_string(),
            body: "Test body".to_string(),
            attach_report: true,
        };
        assert!(distributor.validate_channel(&invalid_channel).is_err());
    }

    #[test]
    fn test_webhook_validation() {
        let distributor = WebhookDistributor::new(30);

        // 有效的 Webhook 配置
        let valid_channel = DistributionChannel::Webhook {
            url: "https://example.com/webhook".to_string(),
            method: HttpMethod::Post,
            headers: HashMap::new(),
            include_data: false,
        };
        assert!(distributor.validate_channel(&valid_channel).is_ok());

        // 无效的 URL
        let invalid_channel = DistributionChannel::Webhook {
            url: "not-a-url".to_string(),
            method: HttpMethod::Post,
            headers: HashMap::new(),
            include_data: false,
        };
        assert!(distributor.validate_channel(&invalid_channel).is_err());
    }
}
