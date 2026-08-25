# shared/base_factory.py
"""
BaseFactory provides common functionality for both Dark and Ghost Factories.
This includes SMS integration, provenance tracking, event publishing, and metric recording.
"""

from typing import Dict, Any, Optional
import logging

logger = logging.getLogger(__name__)


class BaseFactory:
    """Abstract base class for factories, providing shared infrastructure."""

    def __init__(self, config: Optional[Dict[str, Any]] = None):
        self.config = config or {}
        self.event_bus = self._initialize_event_bus()
        self.lattice_client = self._initialize_lattice_client()
        logger.info("BaseFactory initialized")

    def _initialize_event_bus(self):
        # Placeholder for event bus initialization (e.g., FactoryEventBus)
        logger.debug("Initializing event bus (stub)")
        return None

    def _initialize_lattice_client(self):
        # Placeholder for Lattice client initialization
        logger.debug("Initializing Lattice client (stub)")
        return None

    def publish_event(self, event_type: str, payload: Dict[str, Any]):
        """Publish an event to the factory event bus."""
        if self.event_bus:
            logger.info(f"Publishing event: {event_type} with payload {payload}")
            # self.event_bus.publish(event_type, payload)
        else:
            logger.warning(f"Event bus not initialized. Skipping event: {event_type}")

    def record_metric(self, metric_name: str, value: Any, tags: Optional[Dict[str, str]] = None):
        """Record a metric."""
        logger.info(f"Recording metric: {metric_name}={value} with tags {tags}")
        # In a real implementation, this would send metrics to a monitoring system

    def track_provenance(self, entity_id: str, transform_type: str, origin_node: str, agent_id: str):
        """Track provenance of an entity in Lattice/SMS."""
        if self.lattice_client:
            logger.info(f"Tracking provenance for {entity_id}: {transform_type} by {agent_id}")
            # self.lattice_client.track_provenance(...)
        else:
            logger.warning("Lattice client not initialized. Skipping provenance tracking.")


# Example usage (for testing/demonstration)
if __name__ == "__main__":
    base_factory = BaseFactory(config={"test": "value"})
    base_factory.publish_event("factory.test_event", {"data": "hello"})
    base_factory.record_metric("test_metric", 123, {"stage": "init"})
    base_factory.track_provenance("test_entity_1", "creation", "test_agent", "agent_1")
