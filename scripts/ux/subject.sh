#!/usr/bin/env bash
# RFC MK-056 layer L2c — the isolated subject session (dev-team task 044 §1b).
#
#   subject.sh serve <state-dir> <name>   one fresh subject, alive until stopped
#                                         (run it in the background)
#   subject.sh say   <state-dir> <text>   one message in, its reply out
#   subject.sh stop  <state-dir>          close its input; the process exits
#
# One `claude -p` process per subject, spoken to over its own stdin and stdout
# as stream-json. Not `--bg` + SendMessage: under `--restricted` a background
# session opens no message inbox (measured 2026-12-04, Claude Code 2.1.336), so
# nothing can reach it. Nothing here ever uses --resume.
#
# The isolation is the harness's, not a promise in a prompt: --restricted
# confines Read to the working directory and ignores settings, --tools leaves
# Read alone, --strict-mcp-config drops MCP servers. Step 0 of every scenario
# still has to show the refusal (§1d).
set -uo pipefail

die() { printf '[subject] ERROR: %s\n' "$1" >&2; exit 1; }
home=${UX_SUBJECT_HOME:-/tmp/apimokka-l2c}
results() { grep -c '"type":"result"' "$1/out.jsonl"; }

command=${1:-}
dir=${2:-}
[[ -n "$command" && -n "$dir" ]] || die "usage: subject.sh serve|say|stop <state-dir> [name|text]"

case "$command" in
    serve)
        name=${3:-}
        [[ -n "$name" ]] || die "serve: name the subject"
        [[ "$home" == /tmp/* ]] || die "the subject's directory must be under /tmp: $home"
        mkdir -p -- "$dir"
        dir=$(cd -- "$dir" && pwd -P)
        [[ ! -e "$dir/out.jsonl" ]] || die "$dir already held a subject; a fresh subject gets a fresh directory"
        # Everything it could reach is its working directory: frames only.
        stray=$(find "$home" -mindepth 1 ! -path "$home/frames" ! -path "$home/frames/step-*.png")
        [[ -z "$stray" ]] || die "the subject's directory holds more than frames: $stray"
        : > "$dir/in.jsonl"
        : > "$dir/out.jsonl"
        # This session's own CLAUDE_* variables must not follow into it.
        unset_vars=()
        for v in $(compgen -e | grep -E '^CLAUDE'); do unset_vars+=(-u "$v"); done
        args=(-p --input-format stream-json --output-format stream-json --verbose
            --restricted --strict-mcp-config --model sonnet --permission-mode auto
            --tools Read -n "$name")
        printf 'cwd: %s\ncommand: env %s claude %s\nstdin: tail -n +1 -f %s/in.jsonl\n' \
            "$home" "${unset_vars[*]}" "${args[*]}" "$dir" > "$dir/command.txt"
        cd -- "$home" || die "no subject directory: $home"
        # A fifo keeps the feeder's pid known, so `stop` ends exactly it.
        mkfifo -- "$dir/in.fifo"
        tail -n +1 -f "$dir/in.jsonl" > "$dir/in.fifo" &
        printf '%s\n' "$!" > "$dir/feeder.pid"
        env "${unset_vars[@]}" claude "${args[@]}" < "$dir/in.fifo" > "$dir/out.jsonl" 2> "$dir/err.log"
        status=$?
        kill "$(cat "$dir/feeder.pid")" 2>/dev/null
        rm -f -- "$dir/in.fifo" "$dir/feeder.pid"
        exit "$status"
        ;;
    say)
        text=${3:-}
        [[ -n "$text" ]] || die "say: say what?"
        [[ -f "$dir/feeder.pid" ]] || die "no subject at $dir"
        before=$(results "$dir")
        jq -cn --arg t "$text" '{type:"user",message:{role:"user",content:$t}}' >> "$dir/in.jsonl"
        for _ in $(seq 1 240); do
            (( $(results "$dir") > before )) && break
            sleep 1
        done
        (( $(results "$dir") > before )) || die "no reply in 240 s — see $dir/err.log"
        grep '"type":"result"' "$dir/out.jsonl" | tail -1 |
            jq -r 'if .is_error then "ERROR: \(.result // .subtype)" else .result end'
        ;;
    stop)
        [[ -f "$dir/feeder.pid" ]] || die "no subject at $dir"
        kill "$(cat "$dir/feeder.pid")"
        ;;
    *) die "unknown command: $command" ;;
esac
