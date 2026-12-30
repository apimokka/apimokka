#!/usr/bin/env bash
# Self-test for manifest.sh: it must PASS a clean set, and FAIL on (a) a
# deliberately duplicated frame, (b) a frame whose ground contradicts the
# requested theme, (c) a missing frame. Builds synthetic PNGs; needs no
# display. Run: bash scripts/ux/manifest-selftest.sh
set -uo pipefail
script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT

# mkpng <file> <r> <g> <b> <marker-grey> — 100x100 RGB, flat colour, plus one
# marker pixel at (0,0) so two "same ground" frames can still differ.
mkpng() {
    python3 - "$1" "$2" "$3" "$4" "$5" <<'PY'
import sys, zlib, struct
path, r, g, b, m = sys.argv[1], *map(int, sys.argv[2:6])
w = h = 100
rows = b"".join(b"\x00" + bytes([r, g, b]) * w for _ in range(h))
rows = bytearray(rows); rows[1:4] = bytes([m, m, m])
def chunk(k, d): return struct.pack(">I", len(d)) + k + d + struct.pack(">I", zlib.crc32(k + d))
open(path, "wb").write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(bytes(rows))) + chunk(b"IEND", b""))
PY
}

fail=0
expect() { # expect <0|1> <label> <manifest args...>
    local want=$1 label=$2; shift 2
    bash "$script_dir/manifest.sh" "$@" >/dev/null 2>&1
    local got=$?
    if [[ "$got" == "$want" ]]; then
        printf 'ok    %s (exit %s)\n' "$label" "$got"
    else
        printf 'WRONG %s: wanted exit %s, got %s\n' "$label" "$want" "$got"
        fail=1
    fi
}

mkpng "$work/a.png" 222 222 222 10
mkpng "$work/b.png" 222 222 222 20
mkpng "$work/dup.png" 222 222 222 10          # byte-identical to a.png
mkpng "$work/dark.png" 3 3 3 30               # an hcdark ground
mkpng "$work/drift.png" 198 198 198 40        # hclight, software-darkened
mkpng "$work/light.png" 209 210 212 50        # a (darkened) light ground
common=(--renderer software --out "$work/m.md")

expect 0 "clean set passes"                    --theme hclight "${common[@]}" "$work/a.png" "$work/b.png"
expect 1 "duplicated frame fails"              --theme hclight "${common[@]}" "$work/a.png" "$work/dup.png"
expect 1 "wrong-theme frame fails"             --theme hclight "${common[@]}" "$work/a.png" "$work/dark.png"
expect 0 "overlay frame skips the ground check" --theme hclight "${common[@]}" "$work/a.png" "$work/dark.png@overlay"
expect 1 "overlay frame still counts for duplicates" --theme hclight "${common[@]}" "$work/a.png" "$work/dup.png@overlay"
expect 0 "software-darkened hclight still classes as hclight" --theme hclight "${common[@]}" "$work/drift.png"
expect 1 "a light frame is not hclight"        --theme hclight "${common[@]}" "$work/light.png"
expect 0 "a darkened light frame is light"     --theme light "${common[@]}" "$work/light.png"
expect 1 "missing frame fails"                 --theme hclight "${common[@]}" "$work/a.png" "$work/nope.png"
expect 0 "hcdark frame passes as hcdark"       --theme hcdark "${common[@]}" "$work/dark.png"

# Task 100: the manifest says what the pointer was. Whatever the caller passes is
# copied in; a caller that passes nothing is recorded as UNCONTROLLED, never left
# silent and never as controlled.
has() { # has <label> <substring> <manifest>
    if grep -qF -- "$2" "$3"; then printf 'ok    %s\n' "$1"; else printf 'WRONG %s: manifest lacked %q\n' "$1" "$2"; fail=1; fi
}
printf 'pointer: controlled (the host pointer did not reach the application: a transparent overlay took it before the application started)\npointer-enter 521 572\nsummary enters=1 leaves=0 motions=0 buttons=0 axes=0\n' > "$work/pointer.txt"
bash "$script_dir/manifest.sh" --theme hclight "${common[@]}" --pointer "$work/pointer.txt" "$work/a.png" >/dev/null 2>&1
has "--pointer: the controlled line is in the manifest" "- pointer: controlled" "$work/m.md"
has "--pointer: the enter is in the manifest" "- pointer-enter 521 572" "$work/m.md"
has "--pointer: the summary is in the manifest" "- summary enters=1" "$work/m.md"
printf 'pointer: uncontrolled (UX_POINTER_SHIELD=0)\n' > "$work/pointer-off.txt"
bash "$script_dir/manifest.sh" --theme hclight "${common[@]}" --pointer "$work/pointer-off.txt" "$work/a.png" >/dev/null 2>&1
has "--pointer: the escape is recorded as uncontrolled" "- pointer: uncontrolled (UX_POINTER_SHIELD=0)" "$work/m.md"
bash "$script_dir/manifest.sh" --theme hclight "${common[@]}" "$work/a.png" >/dev/null 2>&1
has "no --pointer: recorded as not recorded and uncontrolled" "not recorded by this entry point (uncontrolled)" "$work/m.md"
if grep -qF "controlled (the host pointer" "$work/m.md"; then printf 'WRONG no --pointer must never read as controlled\n'; fail=1; else printf 'ok    …and never as controlled\n'; fi

# Task 103 (D-96): the manifest says what key repeat was, in the same way: what the
# caller passes is copied in; a caller that passes nothing is "not recorded (not
# controlled)", and never "disabled".
printf 'key repeat: disabled (repeat-rate 0 in the nested compositor'"'"'s config)\n' > "$work/keys.txt"
bash "$script_dir/manifest.sh" --theme hclight "${common[@]}" --key-repeat "$work/keys.txt" "$work/a.png" >/dev/null 2>&1
has "--key-repeat: the disabled line is in the manifest" "- key repeat: disabled (repeat-rate 0" "$work/m.md"
bash "$script_dir/manifest.sh" --theme hclight "${common[@]}" "$work/a.png" >/dev/null 2>&1
has "no --key-repeat: recorded as not recorded and not controlled" "- key repeat: not recorded by this entry point (not controlled)" "$work/m.md"
if grep -qF "key repeat: disabled" "$work/m.md"; then printf 'WRONG no --key-repeat must never read as disabled\n'; fail=1; else printf 'ok    …and never as disabled\n'; fi

# Task 110: the manifest says when it was made and how long it took, from a file the
# caller passes in (never from the clock here, so this comparison stays byte-exact).
printf 'timing: started 2026-12-30T10:00:00Z, ended 2026-12-30T10:03:30Z, elapsed 210.000 s\napplication wire log: off (UX_APP_WAYLAND_DEBUG=unset)\n' > "$work/timing.txt"
bash "$script_dir/manifest.sh" --theme hclight "${common[@]}" --timing "$work/timing.txt" "$work/a.png" >/dev/null 2>&1
has "--timing: the record is in the manifest" "- timing: started 2026-12-30T10:00:00Z, ended 2026-12-30T10:03:30Z, elapsed 210.000 s" "$work/m.md"
has "--timing: and the wire log's state" "- application wire log: off (UX_APP_WAYLAND_DEBUG=unset)" "$work/m.md"
cp "$work/m.md" "$work/m-timing-1.md"
bash "$script_dir/manifest.sh" --theme hclight "${common[@]}" --timing "$work/timing.txt" "$work/a.png" >/dev/null 2>&1
if cmp -s "$work/m.md" "$work/m-timing-1.md"; then printf 'ok    the same inputs give a byte-identical manifest\n'; else printf 'WRONG the manifest is not deterministic\n'; fail=1; fi
bash "$script_dir/manifest.sh" --theme hclight "${common[@]}" "$work/a.png" >/dev/null 2>&1
has "no --timing: recorded as not recorded by this entry point" "- timing: not recorded by this entry point" "$work/m.md"
if grep -qE "elapsed [0-9]|started [0-9]" "$work/m.md"; then printf 'WRONG no --timing must never carry a time\n'; fail=1; else printf 'ok    …and never a time or a zero\n'; fi

if (( fail )); then
    printf 'manifest self-test FAILED\n'; exit 1
fi
printf 'manifest self-test passed\n'
