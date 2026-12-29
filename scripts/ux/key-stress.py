#!/usr/bin/env python3
"""Task 097 (D-96): helpers for scripts/ux/key-stress.sh. Diagnostic, not evidence.

  key-stress.py classify <ref-dir> <frame.png>
      Which of the reference states (ref-0.png ...) the frame is, by the number
      of differing pixels, as "<index> <diff-pixels>". Index -1 if none is within
      TOLERANCE (a focused text field's caret blinks, so "identical" cannot mean
      byte-identical: the states differ by thousands of pixels, a caret by tens).

  key-stress.py void <wayland-debug-log> <start-byte> <end-byte>
      Task 103 (D-96). Was any key in that stretch of the log held for as long as
      the repeat delay the compositor advertised (`repeat_info(rate, delay)`)? Such
      a keystroke is VOID: winit synthesises the repeats client-side (they never
      appear on the wire) and the application treats each as a fresh press, so one
      Tab can move the cursor several stops. Prints `ok <max-hold-ms>` or
      `void <hold-ms> <repeats>`; with repeat disabled (`rate 0`) nothing can be
      synthesised and it is never void.

  key-stress.py repeats <hold-ms> <rate> <delay-ms>
      How many repeated presses a hold of that length produces (see repeat_count).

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


def repeat_count(hold_ms: float, rate: int, delay_ms: float) -> int:
    """Repeated `KeyPressed` events winit synthesises for a key held `hold_ms`.

    winit (0.30, wayland/seat/keyboard/mod.rs) arms a timer for `delay` on the
    press, fires a repeat, and reschedules it `gap = 1_000_000 / rate` µs later,
    until the release; `rate == 0` is `RepeatInfo::Disable` and arms nothing.
    This is the IDEAL count. The real one can be lower: each repeat is
    rescheduled from when its callback ran, so drift only ever costs repeats (the
    task 097 run's 1000.1 ms hold is the example: ideal 11, observed effect of 10).
    """
    if rate <= 0 or hold_ms < delay_ms:
        return 0
    gap_ms = (1_000_000 // rate) / 1000.0
    return int((hold_ms - delay_ms) // gap_ms) + 1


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


def _micros(stamp: str) -> int:
    """`HH:MM:SS.uuuuuu` as integer microseconds (floats lose the last digits of a
    time of day, and a hold of exactly the repeat delay would read as just under)."""
    h, m, rest = stamp.split(":")
    sec, _, frac = rest.partition(".")
    return ((int(h) * 60 + int(m)) * 60 + int(sec)) * 1_000_000 + int((frac + "000000")[:6])


REPEAT_INFO = re.compile(r"wl_keyboard#\d+\.repeat_info\((\d+), (\d+)\)")
STAMPED_KEY = re.compile(r"\[([\d:.]+)\]\s+wl_keyboard#(\d+)\.key\((\d+), (\d+), (\d+), (\d+)\)")


def void(log: str, start: int, end: int) -> None:
    with open(log, "rb") as f:
        whole = f.read().decode("utf-8", "replace")
    info = REPEAT_INFO.search(whole)
    rate, delay = (int(info.group(1)), int(info.group(2))) if info else (None, None)
    with open(log, "rb") as f:
        f.seek(start)
        text = f.read(max(end - start, 0)).decode("utf-8", "replace")
    down, longest = {}, 0.0
    for line in text.splitlines():
        m = STAMPED_KEY.search(line)
        if not m:
            continue
        t, kb, key, state = _micros(m.group(1)), m.group(2), m.group(5), m.group(6)
        if state == "1":
            down[(kb, key)] = t
        elif (kb, key) in down:
            longest = max(longest, (t - down.pop((kb, key))) / 1000.0)
    if rate is None:
        # No repeat_info in the log: it cannot be said that nothing repeats.
        print(f"unknown {longest:.1f} 0")
    elif rate > 0 and longest >= delay:
        print(f"void {longest:.1f} {repeat_count(longest, rate, delay)}")
    else:
        print(f"ok {longest:.1f}")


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
    elif len(sys.argv) == 5 and sys.argv[1] == "void":
        void(sys.argv[2], int(sys.argv[3]), int(sys.argv[4]))
    elif len(sys.argv) == 5 and sys.argv[1] == "repeats":
        print(repeat_count(float(sys.argv[2]), int(sys.argv[3]), float(sys.argv[4])))
    elif len(sys.argv) == 5 and sys.argv[1] == "wire":
        wire(sys.argv[2], int(sys.argv[3]), int(sys.argv[4]))
    else:
        print(__doc__)
        sys.exit(2)
