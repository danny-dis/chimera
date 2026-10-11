# build_context/context.py
"""
BuildContext holds the state and results of a Ghost Factory build operation.
"""

from typing import List, Dict, Any, Optional
import datetime


class BuildContext:
    """Manages the context and results of a single build operation."""

    def __init__(self, project_name: str, language: str, description: str = ""):
        self.project_name = project_name
        self.language = language
        self.description = description
        self.start_time = datetime.datetime.now()
        self.end_time: Optional[datetime.datetime] = None
        self.success: bool = False
        self.logs: List[str] = []
        self.artifacts: List[str] = []
        self.metadata: Dict[str, Any] = {}

    def add_log(self, message: str):
        """Adds a timestamped log entry."""
        timestamp = datetime.datetime.now().isoformat()
        self.logs.append(f"[{timestamp}] {message}")

    def add_artifact(self, artifact_path: str):
        """Adds a path to a generated artifact."""
        self.artifacts.append(artifact_path)

    def set_metadata(self, key: str, value: Any):
        """Sets a metadata key-value pair."""
        self.metadata[key] = value

    def finalize(self, success: bool):
        """Finalizes the build context with success status and end time."""
        self.end_time = datetime.datetime.now()
        self.success = success
        self.add_log(f"Build finalized with success: {success}")

    @property
    def duration(self) -> Optional[datetime.timedelta]:
        """Returns the duration of the build if finalized."""
        if self.start_time and self.end_time:
            return self.end_time - self.start_time
        return None

    def to_dict(self) -> Dict[str, Any]:
        """Converts the build context to a dictionary for serialization."""
        return {
            "project_name": self.project_name,
            "language": self.language,
            "description": self.description,
            "start_time": self.start_time.isoformat(),
            "end_time": self.end_time.isoformat() if self.end_time else None,
            "success": self.success,
            "logs": self.logs,
            "artifacts": self.artifacts,
            "metadata": self.metadata,
            "duration_seconds": self.duration.total_seconds() if self.duration is not None else None,
        }

    @classmethod
    def from_dict(cls, data: Dict[str, Any]) -> "BuildContext":
        """Reconstructs a BuildContext from a dictionary."""
        context = cls(data["project_name"], data["language"], data.get("description", ""))
        context.start_time = datetime.datetime.fromisoformat(data["start_time"])
        if data.get("end_time"):
            context.end_time = datetime.datetime.fromisoformat(data["end_time"])
        context.success = data.get("success", False)
        context.logs = data.get("logs", [])
        context.artifacts = data.get("artifacts", [])
        context.metadata = data.get("metadata", {})
        return context

    def __repr__(self):
        return f"BuildContext(project='{self.project_name}', language='{self.language}', success={self.success})"
