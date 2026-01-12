//! 日志和追踪框架
//!
//! 提供结构化日志、分布式追踪和 OpenTelemetry 集成。

use opentelemetry::trace::TracerProvider as _;
use opentelemetry_otlp::{SpanExporter, WithExportConfig};
use opentelemetry_sdk::{
    Resource,
    trace::{Sampler, SdkTracerProvider},
};
use std::sync::OnceLock;
use tracing_subscriber::{
    EnvFilter, Layer,
    fmt::{self, format::FmtSpan},
    layer::SubscriberExt,
    util::SubscriberInitExt,
};

use crate::config::{LogFormat, TelemetryConfig};

/// 全局 TracerProvider 引用，用于后续 shutdown
static TRACER_PROVIDER: OnceLock<SdkTracerProvider> = OnceLock::new();

/// 初始化遥测系统
pub fn init_telemetry(config: &TelemetryConfig) -> anyhow::Result<()> {
    // 构建环境过滤器
    let env_filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(&config.log_level));

    // 根据配置选择日志格式
    let fmt_layer = match config.log_format {
        LogFormat::Json => fmt::layer()
            .json()
            .with_span_events(FmtSpan::CLOSE)
            .with_current_span(true)
            .with_target(true)
            .with_file(true)
            .with_line_number(true)
            .boxed(),
        LogFormat::Pretty => fmt::layer()
            .pretty()
            .with_span_events(FmtSpan::CLOSE)
            .with_target(true)
            .boxed(),
        LogFormat::Compact => fmt::layer()
            .compact()
            .with_span_events(FmtSpan::CLOSE)
            .with_target(true)
            .boxed(),
    };

    // 构建基础 subscriber
    let subscriber = tracing_subscriber::registry()
        .with(env_filter)
        .with(fmt_layer);

    // 如果配置了 OTLP 端点，添加 OpenTelemetry 层
    if let Some(otlp_endpoint) = &config.otlp_endpoint {
        let exporter = SpanExporter::builder()
            .with_tonic()
            .with_endpoint(otlp_endpoint)
            .build()?;

        let tracer_provider = SdkTracerProvider::builder()
            .with_sampler(Sampler::AlwaysOn)
            .with_resource(
                Resource::builder()
                    .with_service_name(config.service_name.clone())
                    .build(),
            )
            .with_batch_exporter(exporter)
            .build();

        let tracer = tracer_provider.tracer(config.service_name.clone());
        let otel_layer = tracing_opentelemetry::layer().with_tracer(tracer);

        // 保存 provider 以便后续 shutdown
        let _ = TRACER_PROVIDER.set(tracer_provider);

        subscriber.with(otel_layer).init();
    } else {
        subscriber.init();
    }

    Ok(())
}

/// 关闭遥测系统
pub fn shutdown_telemetry() {
    if let Some(provider) = TRACER_PROVIDER.get() {
        let _ = provider.shutdown();
    }
}

/// 创建带有上下文的 span
#[macro_export]
macro_rules! span_with_context {
    ($level:expr, $name:expr, $($field:tt)*) => {
        tracing::span!(
            $level,
            $name,
            $($field)*
            otel.kind = "server",
        )
    };
}

/// 日志上下文结构
#[derive(Debug, Clone)]
pub struct LogContext {
    pub tenant_id: Option<String>,
    pub user_id: Option<String>,
    pub request_id: Option<String>,
    pub trace_id: Option<String>,
}

impl LogContext {
    pub fn new() -> Self {
        Self {
            tenant_id: None,
            user_id: None,
            request_id: None,
            trace_id: None,
        }
    }

    pub fn with_tenant(mut self, tenant_id: impl Into<String>) -> Self {
        self.tenant_id = Some(tenant_id.into());
        self
    }

    pub fn with_user(mut self, user_id: impl Into<String>) -> Self {
        self.user_id = Some(user_id.into());
        self
    }

    pub fn with_request(mut self, request_id: impl Into<String>) -> Self {
        self.request_id = Some(request_id.into());
        self
    }

    pub fn with_trace(mut self, trace_id: impl Into<String>) -> Self {
        self.trace_id = Some(trace_id.into());
        self
    }
}

impl Default for LogContext {
    fn default() -> Self {
        Self::new()
    }
}

/// 结构化日志宏
#[macro_export]
macro_rules! log_event {
    ($level:ident, $ctx:expr, $($arg:tt)*) => {
        tracing::$level!(
            tenant_id = $ctx.tenant_id.as_deref(),
            user_id = $ctx.user_id.as_deref(),
            request_id = $ctx.request_id.as_deref(),
            trace_id = $ctx.trace_id.as_deref(),
            $($arg)*
        )
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_context() {
        let ctx = LogContext::new()
            .with_tenant("tenant-1")
            .with_user("user-1")
            .with_request("req-123");

        assert_eq!(ctx.tenant_id, Some("tenant-1".to_string()));
        assert_eq!(ctx.user_id, Some("user-1".to_string()));
        assert_eq!(ctx.request_id, Some("req-123".to_string()));
    }
}
