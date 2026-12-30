#!/usr/bin/env python3
"""Task 097 (D-96): helpers for scripts/ux/key-stress.sh. Diagnostic, not evidence.

  key-stress.py classify <ref-dir> <frame.png>
      Which of the reference states (ref-0.png ...) the frame is, by the number
      of differing pixels, as "<index> <diff-pixels>". Index -1 if none is within
      TOLERANCE (a focused text field's caret blinks, so "identical" cannot mean
      byte-identical: the states differ by thousands of pixels, a caret by tens).

  key-stress.py repeat-info <wayland-debug-log>
      Task 104. What the compositor advertised, as `<rate> <delay-ms>`: the LAST
      `repeat_info(rate, delay)` in the log (the one in force), or `unknown`. Read
      once before the loop and passed to `void`, not re-read on every Tab.

  key-stress.py void <wayland-debug-log> <start-byte> <end-byte> <rate> <delay-ms> <now>
      Task 103/104 (D-96). Was any key in that stretch of the log held for as long
      as the repeat delay the compositor advertised? Such a keystroke is VOID:
      winit synthesises the repeats client-side (they never appear on the wire) and
      the application treats each as a fresh press, so one Tab can move the cursor
      several stops. `<now>` is `HH:MM:SS.uuuuuu` on the log's own clock (UTC wall
      time: `date -u +%T.%6N`).

      A key whose release is in the window has an EXACT hold. A key still DOWN at
      the end of the window has only a lower bound: elapsed since its press. If that
      floor already reaches the delay the keystroke is already void and no release
      need be waited for; below it, it is `pending`, undecided. Prints
        void <ms> <repeats> exact|floor     (a floor's ms and repeats are floors)
        ok <ms> exact|floor                 (rate 0: nothing can be synthesised)
        pending <ms> floor                  (down, not yet at the delay)
        pending 0.0 none                    (repeat on and NO press in the window: the
                                             keystroke is unaccounted for, not clean)

  key-stress.py typed <log> <start> <end>
      Task 110. `presses <n>`: the key presses the application's wire log holds in the
      byte window, for ux_app_type_text's death to say where a character was lost.

  key-stress.py wait <settle-s> <rate> <delay-ms>
      Task 104. How long to wait after sending a Tab before looking: the settle,
      or, when repeat is on (rate > 0), at least the delay plus 100 ms, so that a key
      that never releases has a floor that reaches the delay when it is looked at.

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


def wait_seconds(settle: float, rate: int, delay_ms: float) -> float:
    return max(settle, delay_ms / 1000.0 + 0.1) if rate > 0 else settle


def repeat_info(log: str) -> None:
    """The LAST repeat_info in the log is the one in force."""
    with open(log, "rb") as f:
        found = REPEAT_INFO.findall(f.read().decode("utf-8", "replace"))
    print(f"{found[-1][0]} {found[-1][1]}" if found else "unknown")


def void(log: str, start: int, end: int, rate: int, delay: float, now: str) -> None:
    with open(log, "rb") as f:
        f.seek(start)
        text = f.read(max(end - start, 0)).decode("utf-8", "replace")
    now_us = _micros(now)
    down, longest, presses = {}, 0.0, 0
    for line in text.splitlines():
        m = STAMPED_KEY.search(line)
        if not m:
            continue
        t, kb, key, state = _micros(m.group(1)), m.group(2), m.group(5), m.group(6)
        if state == "1":
            presses += 1
            down[(kb, key)] = t
        elif (kb, key) in down:
            longest = max(longest, (t - down.pop((kb, key))) / 1000.0)
    # Still down at the end of the window: the hold so far, a lower bound.
    #
    # What is relied on, and what is NOT: the window's byte offset starts before the
    # key is sent, but that says nothing about whether the application has READ the
    # press by the time `now` is taken. It had not, in two of task 097's five
    # anomalies (the press was read 1.6 s after the send). So a window with no press
    # in it is not "nothing happened", it is "cannot see": with repeat on it is
    # `pending`, never `ok` (task 105). A release with no press in the window is the
    # same: the press is not accounted for.
    if rate > 0 and presses == 0:
        print("pending 0.0 none")
        return
    floor = max(((now_us - t) % 86_400_000_000 / 1000.0 for t in down.values()), default=None)
    exact = floor is None or longest >= floor
    hold = longest if exact else floor
    kind = "exact" if exact else "floor"
    if rate > 0 and hold >= delay:
        print(f"void {hold:.1f} {repeat_count(hold, rate, delay)} {kind}")
    elif rate > 0 and not exact:
        print(f"pending {hold:.1f} floor")
    else:
        print(f"ok {hold:.1f} {kind}")


def typed(log: str, start: int, end: int) -> None:
    """Task 110: how many key PRESSES the application's wire log holds in a byte window."""
    with open(log, "rb") as f:
        f.seek(start)
        text = f.read(max(end - start, 0)).decode("utf-8", "replace")
    print(f"presses {sum(1 for m in map(KEY.search, text.splitlines()) if m and m.group(5) == '1')}")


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
    elif len(sys.argv) == 5 and sys.argv[1] == "typed":
        typed(sys.argv[2], int(sys.argv[3]), int(sys.argv[4]))
    elif len(sys.argv) == 5 and sys.argv[1] == "wait":
        print(f"{wait_seconds(float(sys.argv[2]), int(sys.argv[3]), float(sys.argv[4])):g}")
    elif len(sys.argv) == 3 and sys.argv[1] == "repeat-info":
        repeat_info(sys.argv[2])
    elif len(sys.argv) == 8 and sys.argv[1] == "void":
        void(sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), int(sys.argv[5]), float(sys.argv[6]), sys.argv[7])
    elif len(sys.argv) == 5 and sys.argv[1] == "repeats":
        print(repeat_count(float(sys.argv[2]), int(sys.argv[3]), float(sys.argv[4])))
    elif len(sys.argv) == 5 and sys.argv[1] == "wire":
        wire(sys.argv[2], int(sys.argv[3]), int(sys.argv[4]))
    else:
        print(__doc__)
        sys.exit(2)
