#!/usr/bin/env python3
"""Task 097 (D-96): helpers for scripts/ux/key-stress.sh. Diagnostic, not evidence.

  key-stress.py classify <ref-dir> <frame.png>
      Which of the reference states (ref-0.png ...) the frame is, by the number
      of differing pixels, as "<index> <diff-pixels>". Index -1 if none is within
      TOLERANCE (a focused text field's caret blinks, so "identical" cannot mean
      byte-identical: the states differ by thousands of pixels, a caret by tens).

  key-stress.py wire <wayland-debug-log> <start-byte> <end-byte>
      What the APPLICATION received between two offsets of its WAYLAND_DEBUG=client
      log, as one line: key presses and releases (with the evdev key codes),
      modifier events (with their values), keyboard enter/leave, and how many
      commits it made and frame callbacks it was sent. This is the wire-level
      truth about one key: it separates "the compositor delivered something else"
      from "the application did something else with what it was given".
"""
import re
import sys

TOLERANCE = 150


def classify(ref_dir: str, frame: str) -> None:
    from PIL import Image, ImageChops

    im = Image.open(frame).convert("RGB")
    best, best_n, i = -1, None, 0
    while True:
        try:
            ref = Image.open(f"{ref_dir}/ref-{i}.png").convert("RGB")
        except FileNotFoundError:
            break
        if ref.size == im.size:
            diff = ImageChops.difference(ref, im).convert("L").point(lambda v: 255 if v else 0)
            n = sum(1 for v in diff.get_flattened_data() if v) if hasattr(diff, "get_flattened_data") else sum(1 for v in diff.getdata() if v)
            if best_n is None or n < best_n:
                best, best_n = i, n
        i += 1
    if best_n is None or best_n > TOLERANCE:
        print(f"-1 {best_n if best_n is not None else -1}")
    else:
        print(f"{best} {best_n}")


KEY = re.compile(r"wl_keyboard#(\d+)\.key\((\d+), (\d+), (\d+), (\d+)\)")
MODS = re.compile(r"wl_keyboard#(\d+)\.modifiers\((\d+), (\d+), (\d+), (\d+), (\d+)\)")
ENTER = re.compile(r"wl_keyboard#\d+\.enter\(")
LEAVE = re.compile(r"wl_keyboard#\d+\.leave\(")
COMMIT = re.compile(r"-> wl_surface#\d+\.commit\(\)")
DONE = re.compile(r"wl_callback#\d+\.done\(")


def wire(log: str, start: int, end: int) -> None:
    with open(log, "rb") as f:
        f.seek(start)
        text = f.read(max(end - start, 0)).decode("utf-8", "replace")
    pressed, released, mods = [], [], []
    enters = leaves = commits = dones = 0
    for line in text.splitlines():
        m = KEY.search(line)
        if m:
            # group(1) is the keyboard object: the application holds two (two
            # wl_seat bindings), and each is sent every key.
            (pressed if m.group(5) == "1" else released).append(f"{m.group(1)}:{m.group(4)}")
            continue
        m = MODS.search(line)
        if m:
            mods.append(f"{m.group(1)}:dep={m.group(3)},lat={m.group(4)},lock={m.group(5)}")
            continue
        if ENTER.search(line):
            enters += 1
        elif LEAVE.search(line):
            leaves += 1
        elif COMMIT.search(line):
            commits += 1
        elif DONE.search(line):
            dones += 1
    print(
        f"press={'/'.join(pressed) or '-'} release={'/'.join(released) or '-'} "
        f"mods={';'.join(mods) or '-'} kb-enter={enters} kb-leave={leaves} "
        f"commits={commits} frame-done={dones}"
    )


if __name__ == "__main__":
    if len(sys.argv) == 4 and sys.argv[1] == "classify":
        classify(sys.argv[2], sys.argv[3])
    elif len(sys.argv) == 5 and sys.argv[1] == "wire":
        wire(sys.argv[2], int(sys.argv[3]), int(sys.argv[4]))
    else:
        print(__doc__)
        sys.exit(2)
