"""Replay focus races without kitty, a compositor, real timers or subprocesses."""

import runpy
import subprocess
import sys
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import Mock, call, patch


class WatcherTest(unittest.TestCase):
    """Load a fresh watcher per test and manually deliver queued timers."""

    def setUp(self) -> None:
        """Use OS window 7 as the dropdown and 0 as external focus."""
        # window identifies our pane. focused returns the current OS owner.
        self.window = SimpleNamespace(os_window_id=7)
        self.focused = Mock(return_value=0)
        # timer allocates two distinct handles to test superseded callbacks.
        self.timer = Mock(side_effect=[1, 2])
        # api provides only the two kitty functions used by the example.
        api = SimpleNamespace(current_focused_os_window_id=self.focused, add_timer=self.timer)
        # path locates the actual watcher independently of the working directory.
        path = Path(__file__).resolve().parents[1] / "examples" / "kitty_focus.py"
        with patch.dict(sys.modules, {"kitty.fast_data_types": api}):
            # notify retains this instance's private module state.
            self.notify = runpy.run_path(str(path))["on_focus_change"]
        # ok is the exact acknowledgement. run captures dispatches for assertions.
        self.ok = subprocess.CompletedProcess([], 0, "ok", "")
        self.run = self.enterContext(patch("subprocess.run", return_value=self.ok))
        self.enterContext(patch("sys.stderr"))

    def notify_focus(self, focused: bool) -> None:
        """Set simulated OS ownership to focused before invoking kitty's hook."""
        self.focused.return_value = 7 if focused else 0
        self.notify(None, self.window, {})

    def test_timeout_after_delivery(self) -> None:
        """An uncertain focus-in must not suppress the next blur."""
        self.run.side_effect = [self.ok, subprocess.TimeoutExpired("hyprctl", 0.25), self.ok]
        self.notify_focus(False)
        self.notify_focus(True)
        self.notify_focus(False)
        self.notify_focus(False)
        # action enumerates expected transitions including the timed-out send.
        self.assertEqual(self.run.call_args_list, [
            call(["hyprctl", "dispatch", f'hl.dsp.event("hpwl:{action}:kitty-quick-access")'],
                 capture_output=True, text=True, timeout=0.25, check=False)
            for action in ("blur", "focus", "blur")
        ])
        self.timer.assert_not_called()

    def test_failed_retry_stops(self) -> None:
        """Neither a bad reply nor a failed retry may poison duplicate detection."""
        self.run.side_effect = [self.ok, subprocess.CompletedProcess([], 0, "error", ""),
                                OSError(), self.ok]
        self.notify_focus(True)
        self.notify_focus(False)
        # retry, delay in seconds and repeats come from the captured timer request.
        retry, delay, repeats = self.timer.call_args.args
        self.assertEqual((delay, repeats), (0.05, False))
        retry(1)
        self.timer.assert_called_once()
        self.notify_focus(True)
        self.assertEqual(self.run.call_count, 4)

    def test_superseded_blur(self) -> None:
        """Deliver old and new timers out of order across a focus round trip."""
        self.run.side_effect = [OSError(), self.ok, subprocess.CompletedProcess([], 1, "ok", ""), self.ok]
        self.notify_focus(False)
        # old is the first scheduled blur. It must not consume the newer timer.
        old = self.timer.call_args.args[0]
        self.notify_focus(True)
        old(1)
        self.notify_focus(False)
        old(1)
        self.assertEqual(self.run.call_count, 3)
        self.timer.call_args.args[0](2)
        self.notify_focus(False)
        self.assertEqual(self.run.call_count, 4)
        self.assertIn("hpwl:blur:", self.run.call_args.args[0][-1])

    def test_focus_returns_before_callback(self) -> None:
        """Live OS state vetoes a retry even before the next hook runs."""
        self.run.side_effect = subprocess.TimeoutExpired("hyprctl", 0.25)
        self.notify_focus(False)
        self.focused.return_value = 7
        self.timer.call_args.args[0](1)
        self.run.assert_called_once()
