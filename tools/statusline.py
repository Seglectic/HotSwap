#!/usr/bin/env python3
"""Claude Code status line for Hot Swap.

Claude Code runs this after each reply and passes session JSON on stdin. Plan usage
(`rate_limits.five_hour` / `seven_day`: used_percentage 0-100, resets_at epoch seconds)
is saved to Hot Swap's data dir as usage.json for the app's meters, then a short status
line is printed. Only those two windows and a timestamp are written; nothing else from
the session is kept.

settings.json:  "statusLine": {"type": "command", "command": "python3 -I <this file>"}
"""
import json
import os
import sys
import time
from pathlib import Path


def data_dir() -> Path:
    if os.environ.get("HOTSWAP_DATA"):
        return Path(os.environ["HOTSWAP_DATA"])
    default = "Library/Application Support" if sys.platform == "darwin" else ".local/share"
    base = os.environ.get("XDG_DATA_HOME") or Path.home() / default
    return Path(base) / "hotswap"


def window(rl: dict, name: str):
    w = rl.get(name)
    if not isinstance(w, dict) or "used_percentage" not in w:
        return None
    return {"used_percentage": float(w["used_percentage"]), "resets_at": int(w.get("resets_at") or 0)}


def save(rl: dict) -> None:
    usage = {"five_hour": window(rl, "five_hour"), "seven_day": window(rl, "seven_day"), "updated_at": int(time.time())}
    if usage["five_hour"] is None and usage["seven_day"] is None:
        return
    d = data_dir()
    d.mkdir(parents=True, exist_ok=True)
    tmp = d / "usage.json.tmp"
    tmp.write_text(json.dumps(usage))
    tmp.replace(d / "usage.json")


def main() -> None:
    try:
        data = json.load(sys.stdin)
    except Exception:
        data = {}
    rl = data.get("rate_limits") or {}
    if isinstance(rl, dict):
        try:
            save(rl)
        except OSError:
            pass  # never break the status line over the side file

    model = (data.get("model") or {}).get("display_name") or ""
    folder = os.path.basename((data.get("workspace") or {}).get("current_dir") or data.get("cwd") or "")
    parts = [p for p in (model, folder) if p]
    for label, name in (("5h", "five_hour"), ("wk", "seven_day")):
        w = window(rl, name) if isinstance(rl, dict) else None
        if w:
            parts.append(f"{label} {w['used_percentage']:.0f}%")
    print(" · ".join(parts))


if __name__ == "__main__":
    main()
