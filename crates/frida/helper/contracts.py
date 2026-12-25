"""Private extension ports and shared route helpers. Test doubles do not register product support."""
import time
from typing import Any, Protocol
from errors import BridgeError
from session_model import SessionDescriptor, TargetIdentity


class TargetProvider(Protocol):
    def bind(self, target: TargetIdentity) -> TargetIdentity: ...
    def verify_attached(self, session: Any, target: TargetIdentity) -> None: ...
    def verify_agent(self, target: TargetIdentity, receipt: dict) -> None: ...


class AttachedTransport(Protocol):
    session: Any
    def close(self) -> None: ...


class TransportConnector(Protocol):
    def attach(self, target: TargetIdentity) -> AttachedTransport: ...


class Route(Protocol):
    name: str
    submitted: bool
    @staticmethod
    def validate_binding(state: SessionDescriptor) -> None: ...
    def open(self) -> None: ...
    def request(self, request: dict) -> Any: ...
    def close(self) -> None: ...


def select_exact_target(pages, target_id, message):
    matches = [p for p in pages if p["id"] == target_id]
    if len(matches) != 1:
        raise BridgeError("target_not_found", message, "NotExecuted")
    return matches[0]


def close_pinned_agent(script, *, is_closed, timeout=4.0, timeout_message):
    if not script:
        return
    script.exports_sync.shutdown()
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if is_closed(script.exports_sync.status()):
            return
        time.sleep(0.02)
    raise BridgeError("connection", timeout_message, "Unknown")
