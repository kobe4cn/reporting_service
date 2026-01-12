//! NATS 消息队列客户端
//!
//! 提供事件发布/订阅和工作队列功能。

use async_nats::{
    jetstream::{self, consumer::PullConsumer, stream::Stream, Context},
    Client, ConnectOptions, Subscriber,
};
use insightflow_common::config::NatsConfig;
use serde::{de::DeserializeOwned, Serialize};
use std::time::Duration;
use tracing::{debug, info, instrument};

/// 消息队列管理器
#[derive(Clone)]
pub struct MessageQueue {
    client: Client,
    jetstream: Context,
}

impl MessageQueue {
    /// 连接消息队列
    #[instrument(skip(config))]
    pub async fn connect(config: &NatsConfig) -> Result<Self, MqError> {
        let options = ConnectOptions::new().connection_timeout(Duration::from_secs(10));

        let client = if config.cluster_urls.is_empty() {
            async_nats::connect_with_options(&config.url, options).await?
        } else {
            let mut urls = vec![config.url.clone()];
            urls.extend(config.cluster_urls.clone());
            async_nats::connect_with_options(urls, options).await?
        };

        let jetstream = jetstream::new(client.clone());

        info!("NATS connection established");

        Ok(Self { client, jetstream })
    }

    /// 发布消息到主题
    #[instrument(skip(self, payload))]
    pub async fn publish<T: Serialize>(&self, subject: &str, payload: &T) -> Result<(), MqError> {
        let data = serde_json::to_vec(payload)?;
        self.client.publish(subject.to_string(), data.into()).await?;
        debug!(subject = %subject, "Message published");
        Ok(())
    }

    /// 发布事件
    #[instrument(skip(self, event))]
    pub async fn publish_event<E: Event>(&self, event: &E) -> Result<(), MqError> {
        let subject = E::subject();
        self.publish(&subject, event).await
    }

    /// 订阅主题
    pub async fn subscribe(&self, subject: &str) -> Result<Subscriber, MqError> {
        let subscriber = self.client.subscribe(subject.to_string()).await?;
        info!(subject = %subject, "Subscribed to subject");
        Ok(subscriber)
    }

    /// 创建或获取 JetStream 流
    pub async fn get_or_create_stream(
        &self,
        name: &str,
        subjects: Vec<String>,
    ) -> Result<Stream, MqError> {
        let stream = self
            .jetstream
            .get_or_create_stream(jetstream::stream::Config {
                name: name.to_string(),
                subjects,
                retention: jetstream::stream::RetentionPolicy::WorkQueue,
                max_age: Duration::from_secs(86400 * 7), // 7 天
                ..Default::default()
            })
            .await
            .map_err(|e| MqError::JetStream(e.to_string()))?;

        info!(stream = %name, "JetStream stream ready");
        Ok(stream)
    }

    /// 创建消费者
    pub async fn create_consumer(
        &self,
        stream: &Stream,
        name: &str,
    ) -> Result<PullConsumer, MqError> {
        let consumer = stream
            .get_or_create_consumer(
                name,
                jetstream::consumer::pull::Config {
                    durable_name: Some(name.to_string()),
                    ack_policy: jetstream::consumer::AckPolicy::Explicit,
                    max_deliver: 3,
                    ack_wait: Duration::from_secs(30),
                    ..Default::default()
                },
            )
            .await
            .map_err(|e| MqError::JetStream(e.to_string()))?;

        info!(consumer = %name, "Consumer created");
        Ok(consumer)
    }

    /// 发布到 JetStream
    pub async fn publish_to_stream<T: Serialize>(
        &self,
        subject: &str,
        payload: &T,
    ) -> Result<(), MqError> {
        let data = serde_json::to_vec(payload)?;
        let ack_future = self.jetstream
            .publish(subject.to_string(), data.into())
            .await
            .map_err(|e| MqError::Publish(e.to_string()))?;
        ack_future.await.map_err(|e| MqError::Publish(e.to_string()))?;
        debug!(subject = %subject, "Message published to stream");
        Ok(())
    }

    /// 健康检查
    pub async fn health_check(&self) -> Result<(), MqError> {
        // 尝试发布一个测试消息
        self.client
            .publish("health.check".to_string(), "ping".into())
            .await?;
        Ok(())
    }
}

/// 事件 trait
pub trait Event: Serialize + DeserializeOwned + Send + Sync {
    fn subject() -> String;
    fn event_type() -> &'static str;
}

/// 预定义事件主题
pub mod subjects {
    pub const TENANT_CREATED: &str = "events.tenant.created";
    pub const TENANT_UPDATED: &str = "events.tenant.updated";
    pub const TENANT_DELETED: &str = "events.tenant.deleted";

    pub const USER_CREATED: &str = "events.user.created";
    pub const USER_UPDATED: &str = "events.user.updated";
    pub const USER_DELETED: &str = "events.user.deleted";

    pub const DATASOURCE_CONNECTED: &str = "events.datasource.connected";
    pub const DATASOURCE_SYNCED: &str = "events.datasource.synced";
    pub const DATASOURCE_ERROR: &str = "events.datasource.error";

    pub const DATASET_CREATED: &str = "events.dataset.created";
    pub const DATASET_UPDATED: &str = "events.dataset.updated";

    pub const DASHBOARD_CREATED: &str = "events.dashboard.created";
    pub const DASHBOARD_PUBLISHED: &str = "events.dashboard.published";

    pub const QUERY_EXECUTED: &str = "events.query.executed";
    pub const QUERY_SLOW: &str = "events.query.slow";

    pub const CACHE_INVALIDATE: &str = "commands.cache.invalidate";
    pub const REPORT_GENERATE: &str = "commands.report.generate";
}

/// 消息队列错误
#[derive(Debug, thiserror::Error)]
pub enum MqError {
    #[error("NATS error: {0}")]
    Nats(#[from] async_nats::Error),

    #[error("NATS publish error: {0}")]
    Publish(String),

    #[error("NATS subscribe error: {0}")]
    Subscribe(#[from] async_nats::SubscribeError),

    #[error("NATS connect error: {0}")]
    Connect(String),

    #[error("JetStream error: {0}")]
    JetStream(String),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}

impl From<async_nats::PublishError> for MqError {
    fn from(err: async_nats::PublishError) -> Self {
        MqError::Publish(err.to_string())
    }
}

impl From<async_nats::ConnectError> for MqError {
    fn from(err: async_nats::ConnectError) -> Self {
        MqError::Connect(err.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_subjects() {
        assert_eq!(subjects::TENANT_CREATED, "events.tenant.created");
        assert_eq!(subjects::CACHE_INVALIDATE, "commands.cache.invalidate");
    }
}
