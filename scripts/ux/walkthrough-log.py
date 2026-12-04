#!/usr/bin/env python3
"""Build SCENARIO-<n>.md for an L2c run (dev-team task 044 §6), stdlib only.

  walkthrough-log.py <scenario-dir> <n>

Reads from <scenario-dir>:
  transcript/in.jsonl, out.jsonl   what was sent and what the subject replied
  transcript/command.txt           the startup command as it ran
  steps.tsv                        every input injected and its frame
  meta.md                          goal, entry state, setup, outcome (prose)
  notes.tsv                        the facilitator's judgement, one line per
                                   exchange: exchange, done, landed, advanced,
                                   method check

Everything the subject said is copied from the transcript, never retyped.
"""
import json
import re
import sys
from pathlib import Path


def lines(path):
    return [json.loads(s) for s in path.read_text().splitlines() if s.strip()]


def field(reply, name):
    """The text of one `NAME:` section of a reply, up to the next section."""
    m = re.search(
        rf"^\W*{name}\W*:[ \t]*(.*?)(?=^\W*(?:SEE|WANT|EXPECT|ACTION)\W*:|\Z)",
        reply,
        re.M | re.S,
    )
    return m.group(1).strip() if m else ""


def cell(text):
    return " ".join(text.split()).replace("|", "\\|") or "—"


def main():
    root, n = Path(sys.argv[1]), sys.argv[2]
    t = root / "transcript"
    sent = [m["message"]["content"] for m in lines(t / "in.jsonl")]
    events = lines(t / "out.jsonl")
    replies = [e.get("result", "") for e in events if e.get("type") == "result"]
    init = next(e for e in events if e.get("subtype") == "init")
    notes = {}
    for row in (root / "notes.tsv").read_text().splitlines():
        parts = (row.split("\t") + [""] * 5)[:5]
        notes[int(parts[0])] = parts[1:]
    if len(replies) != len(sent):
        sys.exit(f"{len(sent)} messages but {len(replies)} replies")

    out = [f"# Scenario {n}", "", "## Isolation (§1d), verbatim", ""]
    out += [f"> {s}" if s else ">" for s in replies[0].splitlines()]
    out += [
        "",
        "## Subject",
        "",
        "| Field | Value |",
        "|---|---|",
        f"| Session id | `{init['session_id']}` |",
        f"| Model | {init['model']} (Claude Code {init['claude_code_version']}) |",
        f"| Tools the harness gave it | {', '.join(init['tools'])} |",
        f"| MCP servers | {len(init['mcp_servers']) or 'none'} |",
        f"| Memory paths | {init.get('memory_paths') or 'none'} |",
        "",
        "Startup, as it ran:",
        "",
        "```",
        (t / "command.txt").read_text().rstrip(),
        "```",
        "",
        (root / "meta.md").read_text().rstrip(),
        "",
        f"**Exchanges:** {len(sent) - 2} action replies after the briefing's "
        f"first ({len(sent) - 1} frames or re-sends; the isolation check is extra).",
        "",
        "## Steps",
        "",
        "| # | Frame shown | Stated intent | Expected | Action asked | Done by facilitator | Click on named target | Advanced | Method check |",
        "|---|---|---|---|---|---|---|---|---|",
    ]
    for k in range(1, len(sent)):
        frame = re.findall(r"step-\d+\.png", sent[k])
        done, landed, advanced, method = notes.get(k, ["", "", "", ""])
        r = replies[k]
        out.append(
            "| "
            + " | ".join(
                [
                    str(k),
                    frame[-1] if frame else "—",
                    cell(field(r, "WANT")),
                    cell(field(r, "EXPECT")),
                    cell(field(r, "ACTION")),
                    cell(done),
                    cell(landed),
                    cell(advanced),
                    cell(method),
                ]
            )
            + " |"
        )
    out += [
        "",
        "`Frame shown` is the handover name; `steps.tsv` names the frame of record",
        "in `frames/` (an unchanged screen is filed once).",
        "",
        "## Replies, verbatim",
        "",
    ]
    for k in range(1, len(sent)):
        out += [f"### Exchange {k}", "", "```", replies[k].replace("```", "'''"), "```", ""]
    (root / f"SCENARIO-{n}.md").write_text("\n".join(out) + "\n")
    print(root / f"SCENARIO-{n}.md")


main()
