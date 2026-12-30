#!/usr/bin/env bash
# RFC MK-056 layer L2 — apimokka-specific keyboard navigation, built on
# scripts/ux/lib.sh's generic rig primitives.
#
# Every function here sends ONE key (or one character) via wtype, then WAITS
# for the application to show the state that key produces (lib.sh's
# ux_await_frame: the frame leaves the previous one and holds still, up to a
# deadline) before the next key is sent — task 090. There are no fixed pauses
# and nothing is ever replayed: a key that does not take effect ends the run,
# naming the state it waited for. Checkpoint frames go to
# <out-dir>/_checkpoints/, not the run's own deliverable evidence; callers
# capture deliverable frames separately (ux_evidence_capture), after the state
# they need is already confirmed live.
#
# Sequences below are not guessed: each was driven interactively and
# confirmed against the running application before being written here
# (tasks 035/036 and this task's own session).

set -uo pipefail

_ux_nav_checkpoint_dir() {
    printf '%s/_checkpoints\n' "$1"
}

# _ux_send <display> <kind: key|ctrl|shift> <key>
_ux_send() {
    case "$2" in
        key) ux_wtype_key "$1" "$3" ;;
        ctrl) ux_wtype_ctrl_key "$1" "$3" ;;
        shift) ux_wtype_shift_key "$1" "$3" ;;
        *) ux_die "_ux_send: unknown kind '$2'" ;;
    esac
}

# ux_app_step <display> <sock> <winid> <checkpoint> <prev-hash-var> <kind> <key> <state>
#   [change|quiet]
#
# One key, then the wait for <state>. The only way a key is sent in this file.
ux_app_step() {
    local display=$1 sock=$2 winid=$3 ckpt=$4 prev_var=$5 kind=$6 key=$7 state=$8 want=${9:-change}
    _ux_send "$display" "$kind" "$key"
    ux_await_frame "$sock" "$winid" "$ckpt" "$prev_var" "$state" "$want"
}

# ux_app_type_text <display> <sock> <winid> <checkpoint-dir> <prev-hash-var> <text> <label>
#
# One visible character at a time (a space rides with the character after it,
# since a space alone changes no pixel), each waited for: the text field shows a new
# character, and the frame holds still, before the next is sent. A character
# that is dropped is therefore a death naming WHICH one (D-82: typing the
# Japanese search used to drop keys at a different step each run, silently
# shortening the text). What this cannot see is a character that arrives as the
# WRONG character: the frame changes either way.
# Task 110 (D-82): a dropped character is a death that names WHICH one; this adds
# WHERE it was lost, when the application kept a wire log (UX_APP_WAYLAND_DEBUG=1 and
# UX_APP_STDERR=<file>, which this file never turns on). The rule, so nobody has to
# re-derive it:
#   no key press in the log since the character was sent -> the application never
#       received it: the loss is upstream (wtype, or the nested compositor);
#   a key press in that window -> it received it and did not show it: the loss is the
#       application's own input handling, and the palette is where to look;
#   no log -> that is all it says. It does not guess from the frame (D-99: a check
#       that cannot see its subject must not answer).
# It rides on ux_die (UX_DIE_EXPLAIN) and so cannot soften one: the run still ends there.
#
# Task 111: the hook runs at every death while armed (a screenshot that failed, a frame
# that never held still), and the CONCLUSION is only true of one of them: the frame never
# left (UX_DIE_KIND=frame-never-left, set by ux_await_frame). At any other death it says
# what it counted and stops; it does not reword the conclusion into a hedge, and with no
# log (nothing counted) it says nothing at all.
_ux_typing_log= _ux_typing_start=0
_ux_typing_explain() {
    local end n lost=no
    [[ "${UX_DIE_KIND:-}" == frame-never-left ]] && lost=yes
    if [[ -z "$_ux_typing_log" ]]; then
        [[ "$lost" == no ]] ||
            printf '[ux] Where the character was lost is not known: the application kept no wire log (UX_APP_WAYLAND_DEBUG=1 with UX_APP_STDERR=<file> keeps one).\n'
        return
    fi
    end=$(stat -c %s "$_ux_typing_log" 2>/dev/null) &&
        n=$(python3 "${BASH_SOURCE[0]%/*}/key-stress.py" typed "$_ux_typing_log" "$_ux_typing_start" "$end" 2>/dev/null) ||
        {
            if [[ "$lost" == yes ]]; then
                printf '[ux] Where the character was lost is not known: the application'"'"'s wire log could not be read.\n'
            else
                printf '[ux] The application'"'"'s wire log could not be read.\n'
            fi
            return
        }
    n=${n#presses }
    if [[ "$lost" == no ]]; then
        printf '[ux] The application'"'"'s wire log holds %s key press event(s) since this character was sent.\n' "$n"
    elif [[ "$n" == 0 ]]; then
        printf '[ux] The application'"'"'s wire log holds no key press since this character was sent: the application never received it. The loss is upstream of it (wtype or the nested compositor).\n'
    else
        printf '[ux] The application'"'"'s wire log holds %s key press event(s) since this character was sent: the application received it and did not show it. The loss is its own input handling (the palette).\n' "$n"
    fi
}

ux_app_type_text() {
    local display=$1 sock=$2 winid=$3 dir=$4 prev_var=$5 text=$6 label=$7
    local LC_ALL=C.UTF-8 i ch n pending=
    n=${#text}
    [[ "${text: -1}" != [[:space:]] ]] ||
        ux_die "ux_app_type_text: \"$text\" ends in whitespace; a trailing space changes no pixel, so there is no state to wait for"
    for (( i = 0; i < n; i++ )); do
        ch=${text:i:1}
        # Whitespace draws nothing (only the caret moves, and the caret is a
        # tolerated change): it travels WITH the next visible character, and
        # that character is the state waited for.
        if [[ "$ch" == [[:space:]] ]]; then pending+=$ch; continue; fi
        _ux_typing_log=$(ux_app_wire_log)
        _ux_typing_start=0
        [[ -z "$_ux_typing_log" ]] || _ux_typing_start=$(stat -c %s "$_ux_typing_log")
        UX_DIE_EXPLAIN=_ux_typing_explain
        ux_wtype_text "$display" "$pending$ch"
        ux_await_frame "$sock" "$winid" "$dir/$label-char-$((i + 1)).png" "$prev_var" \
            "character $((i + 1)) of $n ('$ch') of \"$text\" to appear in the field"
        UX_DIE_EXPLAIN=
        pending=
    done
}

# ux_app_select_mode <display> <sock> <winid> <out-dir> <prev-hash-var> <guided|expert>
#
# At the mode picker (first launch, nothing else focusable yet):
# `Region::order_for` returns a single-item list (just `Region::ModePicker`)
# until a mode is chosen, so a SECOND Tab does not move between the two
# cards — `focus_adjacent_region` re-enters that same one-item region,
# which resets the cursor back to its own default (index 0 = "Guided") on
# every press. Found live this session: a run requesting Expert
# consistently landed in Guided instead (confirmed by Settings' own
# "Guidance" pill, not by this function's own log line, which always
# echoed the requested target regardless of what actually got selected).
# Moving to "Expert" (index 1) needs ArrowDown, matching this app's own
# `mode_picker_arrow_keys_move_between_the_two_options` test — not a
# second Tab.
ux_app_select_mode() {
    local display=$1 sock=$2 winid=$3 out_dir=$4 prev_hash_var=$5 mode=$6
    local dir; dir="$(_ux_nav_checkpoint_dir "$out_dir")"
    ux_app_step "$display" "$sock" "$winid" "$dir/mode-1-first-card.png" "$prev_hash_var" key Tab \
        "the mode picker's first card focused"
    if [[ "$mode" == expert ]]; then
        ux_app_step "$display" "$sock" "$winid" "$dir/mode-2-expert-card.png" "$prev_hash_var" key Down \
            "the mode picker's Expert card focused"
    fi
    ux_app_step "$display" "$sock" "$winid" "$dir/mode-3-chosen.png" "$prev_hash_var" key Return \
        "the screen after choosing $mode mode"
    ux_log "mode selected: $mode"
}

# ux_app_open_first_workspace <display> <sock> <winid> <out-dir> <prev-hash-var>
#
# Welcome: one Tab reaches "Open workspace", Enter opens the Dashboard.
# Dashboard: nothing is pre-focused; first Tab reaches "Create new
# workspace", second Tab reaches the search field, third Tab reaches the
# first (pinned) workspace card, Enter opens it onto Routes. (Confirmed by
# single-step live debugging this session — the search field is NOT the
# first Dashboard Tab stop.)
ux_app_open_first_workspace() {
    local display=$1 sock=$2 winid=$3 out_dir=$4 prev_hash_var=$5
    local dir; dir="$(_ux_nav_checkpoint_dir "$out_dir")"
    ux_app_step "$display" "$sock" "$winid" "$dir/open-1-welcome-action.png" "$prev_hash_var" key Tab \
        "Welcome's Open workspace focused"
    ux_app_step "$display" "$sock" "$winid" "$dir/open-2-dashboard.png" "$prev_hash_var" key Return \
        "the Dashboard"
    ux_app_step "$display" "$sock" "$winid" "$dir/open-3-create.png" "$prev_hash_var" key Tab \
        "the Dashboard's Create new workspace focused"
    ux_app_step "$display" "$sock" "$winid" "$dir/open-4-search.png" "$prev_hash_var" key Tab \
        "the Dashboard's search field focused"
    ux_app_step "$display" "$sock" "$winid" "$dir/open-5-first-card.png" "$prev_hash_var" key Tab \
        "the Dashboard's first workspace card focused"
    ux_app_step "$display" "$sock" "$winid" "$dir/open-6-routes.png" "$prev_hash_var" key Return \
        "the first workspace open on Routes"
    # The one state that is not a pixel: the window title carries the
    # workspace's name only once a workspace is open.
    ux_await_title "$sock" "$UX_FOCUS_PID" '* — apimokka' "a workspace open (the window title carries its name)"
    ux_log "first workspace opened, landed on Routes"
}

# ux_app_palette_run <display> <sock> <winid> <out-dir> <prev-hash-var>
#   <search-text> <expect-change: yes|no>
#
# Ctrl+K opens the command palette, types a search string, Down selects
# the (only matching) row, Return runs it, Escape closes the palette if it
# is still open (most commands leave it open; Escape on an already-closed
# palette is a documented no-op for EscapePressed's own overlay gate,
# never a drive error).
#
# <skip-escape: yes|no, default no>: `Message::OpenSaveDiffDrawer` (and
# `OpenValidationDrawer`) close the palette AND raise a new overlay (the
# drawer) in the same update — EscapePressed then reads the DRAWER as the
# topmost overlay and closes *that* (`self.drawer = None`), silently
# undoing the very command just run (found live this session: the drawer
# command's own checkpoint capture came back identical to the frame
# before it, net-zero, not a dropped key). Callers for such commands must
# pass skip-escape=yes.
ux_app_palette_run() {
    local display=$1 sock=$2 winid=$3 out_dir=$4 prev_hash_var=$5
    local search=$6 expect_change=${7:-yes} skip_escape=${8:-no}
    local dir; dir="$(_ux_nav_checkpoint_dir "$out_dir")"
    local tag; tag="$(printf '%s' "$search" | tr -c 'a-zA-Z0-9' '-')"
    local want=change
    [[ "$expect_change" == yes ]] || want=quiet

    # Every key is its own step and waits for its own state; nothing is
    # replayed (Ctrl+K toggles, and a replay after a dropped Return would
    # CLOSE the palette — found live, task 037 round 2).
    ux_app_step "$display" "$sock" "$winid" "$dir/palette-$tag-1-open.png" "$prev_hash_var" ctrl k \
        "the command palette open"
    ux_app_type_text "$display" "$sock" "$winid" "$dir" "$prev_hash_var" "$search" "palette-$tag-2-typed"
    ux_app_step "$display" "$sock" "$winid" "$dir/palette-$tag-3-selected.png" "$prev_hash_var" key Down \
        "the palette's row for \"$search\" selected"
    ux_app_step "$display" "$sock" "$winid" "$dir/palette-$tag-4-ran.png" "$prev_hash_var" key Return \
        "the palette command \"$search\" run" "$want"
    if [[ "$skip_escape" != yes ]]; then
        ux_app_step "$display" "$sock" "$winid" "$dir/palette-$tag-5-closed.png" "$prev_hash_var" key Escape \
            "the palette closed"
    fi
    ux_log "palette command run: $search"
}

# _ux_palette_search <cmd> <locale>
#
# `palette_commands::filtered_indices` filters against the row's own
# *translated* label (`app.t(...)`), not a fixed key — found live this
# session: once locale is ja, an English search string like "go to
# settings" matches zero rows, Enter on an empty filtered list is a
# documented no-op (`palette_keyboard.rs`'s own test), and the resulting
# frame is identical to before, indistinguishable from a dropped key until
# traced this far. Every caller that may run after a locale switch must
# route through this lookup rather than hardcoding one language's text.
# Substrings were chosen checked against crates/i18n/src/ja.rs for
# collisions with other rows (plain "設定" also matches "設定リロード" /
# "Reload config" — "設定へ" does not).
_ux_palette_search() {
    local cmd=$1 locale=$2
    case "$locale" in
        ja)
            case "$cmd" in
                settings) echo "設定へ" ;;
                routes) echo "ルートへ" ;;
                save_diff) echo "保存差分" ;;
                toggle_theme) echo "テーマ" ;;
                test_rule) echo "ルールをテスト" ;;
                trace) echo "トレースへ移動" ;;
                start_server) echo "サーバー起動" ;;
                add_rule) echo "ルール追加" ;;
                save) echo "ワークスペースを保存" ;;
                *) ux_die "_ux_palette_search: no ja text known for '$cmd'" ;;
            esac ;;
        en)
            case "$cmd" in
                settings) echo "go to settings" ;;
                routes) echo "go to routes" ;;
                save_diff) echo "save diff" ;;
                toggle_theme) echo "toggle theme" ;;
                test_rule) echo "test current rule" ;;
                trace) echo "go to trace" ;;
                start_server) echo "start server" ;;
                add_rule) echo "add rule" ;;  # also matches "Add rule set"; it is listed first
                save) echo "save workspace" ;;
                *) ux_die "_ux_palette_search: no en text known for '$cmd'" ;;
            esac ;;
        *) ux_die "_ux_palette_search: unknown locale '$locale'" ;;
    esac
}

# Theme cycle order, matching ThemeChoice::toggle (app.rs): Light -> Dark
# -> High Contrast Light -> High Contrast Dark -> Light.
_ux_theme_index() {
    case "$1" in
        light) echo 0 ;;
        dark) echo 1 ;;
        hclight) echo 2 ;;
        hcdark) echo 3 ;;
        *) ux_die "unknown theme target: $1" ;;
    esac
}

# ux_app_set_theme <display> <sock> <winid> <out-dir> <prev-hash-var> <target> [locale=en]
#
# Assumes the session starts at Light (every fresh launch's own default)
# and has not been toggled since; toggles forward via the palette's own
# "Toggle theme" row the number of steps the cycle needs, each toggle
# individually verified rather than assuming N sends landed N changes.
ux_app_set_theme() {
    local display=$1 sock=$2 winid=$3 out_dir=$4 prev_hash_var=$5 target=$6 locale=${7:-en}
    local steps; steps=$(_ux_theme_index "$target")
    local search; search=$(_ux_palette_search toggle_theme "$locale")
    local i
    for (( i = 0; i < steps; i++ )); do
        ux_app_palette_run "$display" "$sock" "$winid" "$out_dir" "$prev_hash_var" "$search" yes
    done
    ux_log "theme set to: $target ($steps toggle(s) from Light)"
}

# ux_app_set_locale <display> <sock> <winid> <out-dir> <prev-hash-var> <en|ja>
#
# Locale has exactly two values (Message::ToggleLocale is a flip); assumes
# the session starts at En (every fresh launch's own default).
ux_app_set_locale() {
    local display=$1 sock=$2 winid=$3 out_dir=$4 prev_hash_var=$5 target=$6
    if [[ "$target" == ja ]]; then
        ux_app_palette_run "$display" "$sock" "$winid" "$out_dir" "$prev_hash_var" "change locale" yes
    fi
    ux_log "locale set to: $target"
}

# ux_app_open_settings <display> <sock> <winid> <out-dir> <prev-hash-var> [locale=en]
ux_app_open_settings() {
    local display=$1 sock=$2 winid=$3 out_dir=$4 prev_hash_var=$5 locale=${6:-en}
    local search; search=$(_ux_palette_search settings "$locale")
    ux_app_palette_run "$display" "$sock" "$winid" "$out_dir" "$prev_hash_var" "$search" yes
}

# ux_app_open_trace <display> <sock> <winid> <out-dir> <prev-hash-var> [locale=en]
ux_app_open_trace() {
    local display=$1 sock=$2 winid=$3 out_dir=$4 prev_hash_var=$5 locale=${6:-en}
    local search; search=$(_ux_palette_search trace "$locale")
    ux_app_palette_run "$display" "$sock" "$winid" "$out_dir" "$prev_hash_var" "$search" yes
}

# ux_app_open_routes <display> <sock> <winid> <out-dir> <prev-hash-var> [locale=en]
ux_app_open_routes() {
    local display=$1 sock=$2 winid=$3 out_dir=$4 prev_hash_var=$5 locale=${6:-en}
    local search; search=$(_ux_palette_search routes "$locale")
    ux_app_palette_run "$display" "$sock" "$winid" "$out_dir" "$prev_hash_var" "$search" yes
}

# ux_app_open_save_diff_drawer <display> <sock> <winid> <out-dir> <prev-hash-var> [locale=en]
#
# The mock's own default workspace carries a dirty rule-set file, so the
# save-diff drawer always has content — the one dialog-equivalent surface
# this rig can reach the same way in every configuration.
#
# skip-escape=yes: `OpenSaveDiffDrawer` closes the palette itself and
# opens the drawer in the same update, so the generic trailing Escape
# would close the drawer right back (see ux_app_palette_run's own note).
ux_app_open_save_diff_drawer() {
    local display=$1 sock=$2 winid=$3 out_dir=$4 prev_hash_var=$5 locale=${6:-en}
    local search; search=$(_ux_palette_search save_diff "$locale")
    ux_app_palette_run "$display" "$sock" "$winid" "$out_dir" "$prev_hash_var" "$search" yes yes
}

# ux_app_show_region_cursor <display> <sock> <winid> <out-dir> <prev-hash-var>
#
# One Tab from wherever focus currently is, so the next capture shows a
# visible region-cursor ring — combination 2's own requirement ("the
# keyboard cursor visible on at least one control per screen it covers").
# Strict in every theme: a Tab that leaves the frame unchanged is retried and
# then stops the run.
ux_app_show_region_cursor() {
    local display=$1 sock=$2 winid=$3 out_dir=$4 prev_hash_var=$5
    ux_app_step "$display" "$sock" "$winid" "$(_ux_nav_checkpoint_dir "$out_dir")/cursor-shown.png" "$prev_hash_var" key Tab \
        "the region cursor's ring visible after one Tab"
}

# ux_app_select_first_rule <display> <sock> <winid> <out-dir> <prev-hash-var> [tabs=5] [rule=0]
#   rule: 0-based index of the rule within the first rule set (one extra Down each)
#
# Opens the rule editor: from a freshly opened workspace (nothing on the
# workspace screen has taken a Tab yet — `Region::order_for` then starts at
# the top bar), five Tabs reach the sidebar, Right expands and selects the
# first rule set, Down moves the cursor to its first rule, Return selects it
# and the centre panel becomes the editor (WHEN and RESPOND side by side).
# Not retried: a dropped key mid-sequence would be doubled by a replay, so
# an unchanged frame stops the run instead (call it first, before anything
# else has moved the region cursor, and read the frame it leaves).
ux_app_select_first_rule() {
    local display=$1 sock=$2 winid=$3 out_dir=$4 prev_hash_var=$5 tabs=${6:-5} rule=${7:-0}
    local dir; dir="$(_ux_nav_checkpoint_dir "$out_dir")"
    local i k n=0
    for (( i = 1; i <= tabs; i++ )); do
        ux_app_step "$display" "$sock" "$winid" "$dir/rule-tab-$i.png" "$prev_hash_var" key Tab \
            "Tab $i of $tabs moving the region cursor towards the sidebar"
    done
    for k in Right Down $(for (( i = 0; i < rule; i++ )); do printf 'Down '; done) Return; do
        n=$(( n + 1 ))
        ux_app_step "$display" "$sock" "$winid" "$dir/rule-key-$n-$k.png" "$prev_hash_var" key "$k" \
            "$k in the sidebar (step $n of selecting the rule)"
    done
    ux_log "first rule selected, editor open"
}

# ux_app_open_test_rule <display> <sock> <winid> <out-dir> <prev-hash-var> [locale=en]
#
# The Test Rule dialog, via its palette row (needs a rule selected).
# `TestRuleOpen` closes the palette itself and raises the dialog, so the
# generic trailing Escape would dismiss it again (same trap as the drawer).
ux_app_open_test_rule() {
    local display=$1 sock=$2 winid=$3 out_dir=$4 prev_hash_var=$5 locale=${6:-en}
    local search; search=$(_ux_palette_search test_rule "$locale")
    ux_app_palette_run "$display" "$sock" "$winid" "$out_dir" "$prev_hash_var" "$search" yes yes
}

# ux_app_close_overlay <display> <sock> <winid> <out-dir> <prev-hash-var>
#
# One Escape: dismisses the topmost overlay (Test Rule, drawer, ...).
ux_app_close_overlay() {
    local display=$1 sock=$2 winid=$3 out_dir=$4 prev_hash_var=$5
    ux_app_step "$display" "$sock" "$winid" "$(_ux_nav_checkpoint_dir "$out_dir")/overlay-closed.png" "$prev_hash_var" key Escape \
        "the topmost overlay closed"
}

# ux_app_tab_times <display> <sock> <winid> <out-dir> <prev-hash-var> <n> [label]
#
# n single Tabs, each waited for on its own (the ring must move and the frame
# hold still before the next; nothing is replayed). Used to walk the region cursor to a field below the fold: the
# application's own `App::scroll_snap_target` scrolls the rule editor's WHEN or
# RESPOND column to the cursor, so this is the same keyboard path a participant
# has, not a rig-side scroll. Editor focus order is regions.rs `editor_fields`
# (after the sidebar: TestRule, Duplicate, MoveUp, MoveDown, Delete, UrlPath,
# UrlPathOp, Method, then HeaderName/Op/Value/Remove per header, AddHeader, then
# BodyPath/Assistant/Op/Value/Remove per body condition, AddBody — Expert).
ux_app_tab_times() {
    local display=$1 sock=$2 winid=$3 out_dir=$4 prev_hash_var=$5 n=$6 label=${7:-tab}
    local dir; dir="$(_ux_nav_checkpoint_dir "$out_dir")"
    local i
    for (( i = 1; i <= n; i++ )); do
        ux_app_step "$display" "$sock" "$winid" "$dir/$label-$i.png" "$prev_hash_var" key Tab \
            "Tab $i of $n ($label) moving the region cursor"
    done
}

# ux_app_key <display> <sock> <winid> <out-dir> <prev-hash-var> <key> [label]
# One verified key (the frame must change).
ux_app_key() {
    local display=$1 sock=$2 winid=$3 out_dir=$4 prev_hash_var=$5 key=$6 label=${7:-key}
    ux_app_step "$display" "$sock" "$winid" "$(_ux_nav_checkpoint_dir "$out_dir")/$label.png" "$prev_hash_var" key "$key" \
        "$key ($label) taking effect"
}

# ux_app_ctrl_key / ux_app_shift_key: the same, with the modifier.
ux_app_ctrl_key() {
    local display=$1 sock=$2 winid=$3 out_dir=$4 prev_hash_var=$5 key=$6 label=${7:-ctrl-key}
    ux_app_step "$display" "$sock" "$winid" "$(_ux_nav_checkpoint_dir "$out_dir")/$label.png" "$prev_hash_var" ctrl "$key" \
        "Ctrl+$key ($label) taking effect"
}
ux_app_shift_key() {
    local display=$1 sock=$2 winid=$3 out_dir=$4 prev_hash_var=$5 key=$6 label=${7:-shift-key}
    ux_app_step "$display" "$sock" "$winid" "$(_ux_nav_checkpoint_dir "$out_dir")/$label.png" "$prev_hash_var" shift "$key" \
        "Shift+$key ($label) taking effect"
}

# ux_app_back_to_dashboard <display> <sock> <winid> <out-dir> <prev-hash-var>
#
# From the workspace with nothing open over it: Tab reaches the top bar's
# workspace switcher, Return opens its menu, two more Tabs reach "Open another
# workspace" (the menu's order is Recent, Open, Create — read from
# `Region::order_for`, not guessed), Return goes to the Dashboard. The
# command palette is inert off the workspace, so this is the only keyboard
# way back (task 080). Each key is a verified one.
ux_app_back_to_dashboard() {
    local display=$1 sock=$2 winid=$3 out_dir=$4 prev_hash_var=$5
    ux_app_key "$display" "$sock" "$winid" "$out_dir" "$prev_hash_var" Tab "to-switcher"
    ux_app_key "$display" "$sock" "$winid" "$out_dir" "$prev_hash_var" Return "menu-open"
    ux_app_key "$display" "$sock" "$winid" "$out_dir" "$prev_hash_var" Tab "to-menu-recent"
    ux_app_key "$display" "$sock" "$winid" "$out_dir" "$prev_hash_var" Tab "to-menu-open"
    ux_app_key "$display" "$sock" "$winid" "$out_dir" "$prev_hash_var" Return "dashboard"
    ux_log "back on the Dashboard"
}

# ux_app_create_named_workspace <display> <sock> <winid> <out-dir> <prev-hash-var> <name>
#
# From the Dashboard with nothing open: Tab reaches "Create new workspace",
# Return opens the wizard, Tab reaches its Name field (which takes the keyboard
# focus), the name is typed, then Tab x5 (Folder, Server, Starter, Cancel,
# Create) and Return ask to create it, Down + Return confirm (the open mock workspace
# has unsaved edits, so the application asks). This is the path a user takes to a workspace
# with a name of their own (task 083); the fixtures are not touched. The
# workspace opens on Routes with its name in the top bar. In every run so far
# the workspace menu is open on the new workspace as soon as it exists (task 083
# did not investigate why: the reducer's ConfirmProceed does not open it), so
# the caller captures the menu first and closes it with Escape.
ux_app_create_named_workspace() {
    local display=$1 sock=$2 winid=$3 out_dir=$4 prev_hash_var=$5 name=$6
    local dir; dir="$(_ux_nav_checkpoint_dir "$out_dir")"
    ux_app_key "$display" "$sock" "$winid" "$out_dir" "$prev_hash_var" Tab "to-create"
    ux_app_key "$display" "$sock" "$winid" "$out_dir" "$prev_hash_var" Return "wizard-open"
    ux_app_key "$display" "$sock" "$winid" "$out_dir" "$prev_hash_var" Tab "to-name-field"
    ux_app_type_text "$display" "$sock" "$winid" "$dir" "$prev_hash_var" "$name" "name-typed"
    ux_app_tab_times "$display" "$sock" "$winid" "$out_dir" "$prev_hash_var" 5 "wizard-to-create"
    ux_app_key "$display" "$sock" "$winid" "$out_dir" "$prev_hash_var" Return "confirm-open"
    # The mock's open workspace has unsaved edits, so Create asks first
    # ("Unsaved edits will be lost"); the dialog is one region of two items
    # and opens on Cancel, so Down (not Tab) reaches Proceed.
    ux_app_key "$display" "$sock" "$winid" "$out_dir" "$prev_hash_var" Down "to-proceed"
    ux_app_key "$display" "$sock" "$winid" "$out_dir" "$prev_hash_var" Return "workspace-created"
    # The first frame that differs from the dialog is not the settled one: in
    # the 880 px English run it showed the new notice over the previous
    # workspace's top bar (task 083). The title is the state that says the new
    # workspace is the open one; the wait above has already held still on it.
    ux_await_title "$sock" "$UX_FOCUS_PID" "$name"' — apimokka' "the new workspace \"$name\" open (the window title carries its name)"
    ux_log "created a workspace named through the wizard"
}

# ux_app_make_bar_busy <display> <sock> <winid> <out-dir> <prev-hash-var> <locale>
#
# Task 084: the busiest top bar the application can reach, by the palette: start
# the server, add a rule and save it (a saved change the running server has not
# loaded: the "Reload required" chip and the Reload button appear), then add
# another rule so the "Unsaved" chip is there too. Server running, a Reload
# pending, unsaved edits: the state task 083 measured as leaving the name 2-48 px
# at the old floor.
ux_app_make_bar_busy() {
    local display=$1 sock=$2 winid=$3 out_dir=$4 prev_hash_var=$5 locale=${6:-en}
    local cmd search skip
    for cmd in start_server add_rule save add_rule; do
        search=$(_ux_palette_search "$cmd" "$locale")
        # "Add rule" closes the palette itself (AddRuleFromPalette), so the
        # trailing Escape would change nothing: skip it (found live, task 084).
        skip=no
        [[ "$cmd" == add_rule ]] && skip=yes
        ux_app_palette_run "$display" "$sock" "$winid" "$out_dir" "$prev_hash_var" "$search" yes "$skip"
    done
}
