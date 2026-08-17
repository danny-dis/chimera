// event_bus.rs - In-memory event bus

use ghost_core::error::Result;
use ghost_core::event::Event;
use ghost_core::ports::EventBus;
use std::sync::Arc;
use tokio::sync::{broadcast, Mutex};
use tracing::{debug, info};

/// In-memory event bus implementation
#[derive(Debug, Clone)]
pub struct InMemoryEventBus {
    sender: Arc<Mutex<broadcast::Sender<Event>>>,
}

impl InMemoryEventBus {
    /// Create a new event bus with the given channel capacity
    pub fn new(capacity: usize) -> Self {
        let (sender, _) = broadcast::channel(capacity);
        Self {
            sender: Arc::new(Mutex::new(sender)),
        }
    }
}

impl Default for InMemoryEventBus {
    fn default() -> Self {
        Self::new(1000)
    }
}

#[async_trait::async_trait]
impl EventBus for InMemoryEventBus {
    async fn publish(&self, event: Event) -> Result<()> {
        let sender = self.sender.lock().await;
        let _ = sender.send(event.clone());
        debug!(event_type = %event.event_type, "Event published");
        Ok(())
    }

    async fn subscribe(&self) -> broadcast::Receiver<Event> {
        let sender = self.sender.lock().await;
        sender.subscribe()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ghost_core::event::EventType;
    use ghost_core::ids::JobId;

    #[tokio::test]
    async fn publish_and_receive_event() {
        let bus = InMemoryEventBus::new(10);
        let mut receiver = bus.subscribe().await;

        let job_id = JobId::new();
        let event = Event::for_job(EventType::JobCreated, job_id);
        bus.publish(event.clone()).await.unwrap();

        let received = receiver.recv().await.unwrap();
        assert_eq!(received.event_type, EventType::JobCreated);
        assert_eq!(received.job_id, Some(job_id));
    }

    #[tokio::test]
    async fn multiple_receivers_get_events() {
        let bus = InMemoryEventBus::new(10);
        let mut receiver1 = bus.subscribe().await;
        let mut receiver2 = bus.subscribe().await;

        let event = Event::system(EventType::SystemStartup);
        bus.publish(event).await.unwrap();

        let r1 = receiver1.recv().await.unwrap();
        let r2 = receiver2.recv().await.unwrap();
        assert_eq!(r1.event_type, EventType::SystemStartup);
        assert_eq!(r2.event_type, EventType::SystemStartup);
    }
}
