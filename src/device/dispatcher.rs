use async_nats::Client;
use futures::StreamExt;
use std::sync::Arc;

pub struct CommandDispatcher {
    nats: Client,
}

impl CommandDispatcher {
    pub fn new(nats: Client) -> Self {
        Self { nats }
    }

    pub async fn dispatch(&self, device_id: &str, payload: &[u8]) -> anyhow::Result<()> {
        let subject = format!("device.{}.commands", device_id);
        self.nats.publish(subject, payload.to_vec().into()).await?;
        tracing::debug!(device_id = %device_id, len = payload.len(), "command dispatched");
        Ok(())
    }

    pub async fn subscribe_results(&self) -> anyhow::Result<async_nats::Subscriber> {
        let sub = self.nats.subscribe("device.*.results").await?;
        Ok(sub)
    }

    pub async fn subscribe_polls(&self) -> anyhow::Result<async_nats::Subscriber> {
        let sub = self.nats.subscribe("device.*.polls").await?;
        Ok(sub)
    }
}

pub async fn spawn_result_handler(nats: Client) {
    if let Ok(mut sub) = nats.subscribe("device.*.results").await {
        tokio::spawn(async move {
            while let Some(msg) = sub.next().await {
                tracing::info!(
                    subject = %msg.subject,
                    bytes = msg.payload.len(),
                    "result received"
                );
            }
        });
    }
}

pub fn create(nats: Client) -> Arc<CommandDispatcher> {
    Arc::new(CommandDispatcher::new(nats))
}
