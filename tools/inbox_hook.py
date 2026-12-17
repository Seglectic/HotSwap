#!/usr/bin/env python3
"""Claude Code hook: deliver messages typed in Hot Swap to a running session.

Hot Swap appends messages to <data>/inbox/<session_id>.jsonl. This hook runs on:
  - PostToolUse       → the message rides along with the tool result (mid-turn)
  - Stop              → the session keeps going with the message instead of stopping
  - UserPromptSubmit  → the message is attached to your next prompt
It claims the inbox file atomically (rename), so a message is delivered once, and logs each
delivery to <data>/delivered.jsonl for Hot Swap to show. With no messages it prints nothing.

settings.json runs it behind a shell check, so sessions with an empty inbox never start Python.
"""
import json
import os
import sys
import time
from pathlib import Path


def data_dir() -> Path:
    if os.environ.get("HOTSWAP_DATA"):
        return Path(os.environ["HOTSWAP_DATA"])
    base = os.environ.get("XDG_DATA_HOME") or os.path.join(os.path.expanduser("~"), ".local", "share")
    return Path(base) / "hotswap"


def safe_id(s: str) -> bool:
    return bool(s) and len(s) <= 100 and all(c.isalnum() or c in "-_" for c in s)


def take(session_id: str) -> list:
    """Claim and read this session's pending messages."""
    inbox = data_dir() / "inbox" / f"{session_id}.jsonl"
    claimed = inbox.with_name(f"{session_id}.taking-{os.getpid()}")
    try:
        os.rename(inbox, claimed)  # atomic: a concurrent hook finds nothing
    except FileNotFoundError:
        return []
    messages = []
    for line in claimed.read_text(encoding="utf-8", errors="replace").splitlines():
        try:
            m = json.loads(line)
        except ValueError:
            continue
        if isinstance(m, dict) and str(m.get("text", "")).strip():
            messages.append(m)
    claimed.unlink(missing_ok=True)
    return messages


def log_delivery(session_id: str, event: str, messages: list) -> None:
    now = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())
    with open(data_dir() / "delivered.jsonl", "a", encoding="utf-8") as f:
        for m in messages:
            f.write(json.dumps({"id": m.get("id"), "session_id": session_id, "text": m.get("text"),
                                "sent_at": m.get("at"), "delivered_at": now, "via": event}) + "\n")


def render(messages: list) -> str:
    # Just the prefix, as a tmux-typed message gets: the hotswap skill says what it means.
    return "\n".join(f"[Hot Swap] {m['text'].strip()}" for m in messages)

def main() -> None:
    try:
        event = json.load(sys.stdin)
    except ValueError:
        return
    session_id = str(event.get("session_id") or "")
    name = event.get("hook_event_name") or ""
    if not safe_id(session_id) or event.get("agent_id"):
        return  # subagents don't take the main session's mail
    messages = take(session_id)
    if not messages:
        return
    try:
        log_delivery(session_id, name, messages)
    except OSError:
        pass
    text = render(messages)
    if name == "Stop":
        out = {"decision": "block", "reason": text}
    else:
        out = {"hookSpecificOutput": {"hookEventName": name, "additionalContext": text}}
    print(json.dumps(out))


if __name__ == "__main__":
    main()
