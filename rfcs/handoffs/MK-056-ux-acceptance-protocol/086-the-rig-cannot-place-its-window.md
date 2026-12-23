# Task 086 — the rig cannot place its window (D-78, then D-70 and task 077's pair)

**RFC:** MK-056. **Written:** 2026-12-23, architect. **Cycle:** C8, **ahead of
the register** — until this is fixed no pixel claim can be made or checked, and
that includes M6's own evidence.

**You diagnosed this correctly and stopped at the right place.** I confirmed it
independently: the host's own window list shows an **unrelated** program tiled
at exactly `1042 x 1144`, which is the geometry your frames came out at. So the
nested compositor's output is the host *tile*, `ux_host_float_and_resize` is not
taking effect, and nothing about it is task 077's or task 084's doing.

**What I checked so you need not repeat it:** niri is **26.04**, and
`move-window-to-floating`, `set-window-width` and `set-window-height` all still
accept `--id` — the rig's syntax is not stale. All three return 0 in your log
(`ux_die` never fired) and the window stayed tiled anyway. **A command that
succeeds and does nothing is the thing to explain.**

## Do

1. **Find out why the three actions no-op.** The hypotheses worth testing, in
   the order I would test them: the **window id** is resolved before the nested
   compositor's window is mapped, so it names something that is gone or not yet
   there; the actions apply but the nested compositor **does not resize its
   output** to follow its host window; or niri 26.04 changed what a bare integer
   means to `set-window-width <CHANGE>`. **Read the geometry back after each
   action** rather than trusting its exit code — that is the missing check in
   `ux_host_float_and_resize` whatever the cause turns out to be.
2. **Make the helper fail loudly instead of quietly.** Whatever the fix, the
   rig must **refuse to capture** when the window is not the size it asked for.
   Today it captured six frames at the wrong size and only stopped because two
   frames happened to be identical. **A wrong-sized frame that gets written is
   worse than a run that dies**, because its MD5 is a number that looks like
   evidence. This is the part of the task I care most about.
3. **Re-shoot the six default baselines** and compare against
   `45ed5170 / c2693e94 / bc761195 / 411fd2c7 / f214cfc2 / b0687a33`. If they
   do not match after the window is the right size again, **stop and tell me**
   — that would mean something moved while we could not see.
4. **Then take task 077's outstanding pair**: the Trace screen with recording
   off (the disabled Pause and the two-line strip) and with recording on and
   paused (the caption flipped and the paused strip), both locales. **D-70
   stays open until that frame exists**; the code is accepted and pushed, the
   pixel is not.

## Do not

- **Do not change the host's configuration**, and do not ask the owner to. The
  rig's job is to work against the machine as it is; an assumption of ours
  broke, and the owner's desktop is not ours to adjust.
- Do not change anything under `crates/` for this. If the fix seems to need an
  application change, that is a finding — bring it back.

## Evidence I will check

- The read-back: the geometry the rig asserts it got, in the log, for each run.
- **A deliberate failure**: show me the helper refusing when the size is wrong,
  the way task 072's machine guard shows its refusal.
- Six MD5s against the six baselines, and task 077's pair.

## One thing I found while reviewing 077, which this task makes urgent

I moved `radius::LG` from 14 to 20 — every primary card and dialog corner in the
application — and **all 677 tests passed**. The appearance layer's guard against
a radius change is the frames, and the frames are what is broken. That is not a
defect to fix here; it is why item 3 is not a formality.
