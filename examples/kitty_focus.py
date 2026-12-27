"""Send quick-access OS focus to hpwl through Hyprland's Lua dispatcher.

Load only in the dropdown. Kitty's event loop serializes callbacks and the
single retry. No terminal contents are read and no background worker runs.
"""

from __future__ import annotations

import subprocess
import sys
from typing import TYPE_CHECKING

from kitty.fast_data_types import add_timer, current_focused_os_window_id

if TYPE_CHECKING:
    from kitty.window import Window

# Match the layer namespace for crash recovery via closelayer.
_CONTEXT = "kitty-quick-access"
# Only an acknowledged state can suppress duplicate pane notifications.
_last_focus: bool | None = None
# Kitty supplies a timer ID. Clearing it disowns even an already queued retry.
_pending_blur: int | None = None


def _send(focused: bool) -> None:
    """Publish keyboard ownership and cache only an explicit acknowledgement.

    focused selects focus or blur. A 250 ms limit bounds the wait inside
    kitty. A timeout can follow delivery, so either failure leaves us unsure.
    """
    global _last_focus
    _last_focus = None
    # action comes only from the OS focus check, never from terminal input.
    action = "focus" if focused else "blur"
    try:
        # result carries hyprctl's process status and dispatcher acknowledgement.
        result = subprocess.run(
            ["hyprctl", "dispatch", f'hl.dsp.event("hpwl:{action}:{_CONTEXT}")'],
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
        # exc explains why delivery cannot be confirmed.
        print("kitty focus event failed:", exc, file=sys.stderr)


def on_focus_change(boss: object, window: Window, data: object) -> None:
    """Use window's OS identity. Kitty's boss and pane-level data are unused.

    A new callback supersedes any pending blur, even if focus changed twice.
    """
    global _pending_blur
    _pending_blur = None
    # Retain only the numeric OS ID across the timer, never the pane object.
    os_id = window.os_window_id
    # focused compares live OS focus with the dropdown, including pane switches.
    focused = current_focused_os_window_id() == os_id
    if focused == _last_focus:
        return
    _send(focused)
    if focused or _last_focus is not None:
        return

    def retry(timer_id: int | None) -> None:
        """Only the current one-shot timer_id may retry a still-valid blur."""
        global _pending_blur
        if timer_id is None or timer_id != _pending_blur:
            return
        _pending_blur = None
        if current_focused_os_window_id() != os_id:
            _send(False)

    # Yield for 50 ms to let queued focus changes run. _send never reschedules.
    _pending_blur = add_timer(retry, 0.05, False)
