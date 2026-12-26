"""Report OS-window focus from kitty's quick access terminal only."""

import subprocess
import sys

from kitty.fast_data_types import current_focused_os_window_id

_last_focus = None


def on_focus_change(boss, window, data):
    """Ignore pane switches and notify Hyprland of keyboard focus changes.

    The callback runs inside kitty. Bound the wait for hyprctl to 250 ms
    and remember only successful sends so a later callback can retry.
    No key presses or terminal contents are inspected.
    """
    global _last_focus
    focused = current_focused_os_window_id() == window.os_window_id
    if focused == _last_focus:
        return
    name = "hpwl-kitty-focus-in" if focused else "hpwl-kitty-focus-out"
    try:
        result = subprocess.run(
            ["hyprctl", "dispatch", f'hl.dsp.event("{name}")'],
            capture_output=True,
            text=True,
            timeout=0.25,
            check=False,
        )
        if result.returncode == 0 and result.stdout.strip() == "ok":
            _last_focus = focused
        else:
            print("kitty focus event failed:", result.stderr, result.stdout, file=sys.stderr)
    except (OSError, subprocess.TimeoutExpired) as exc:
        print("kitty focus event failed:", exc, file=sys.stderr)
