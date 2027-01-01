import http.client
import io
import json
import os
import sys
import unittest
import urllib.error
from contextlib import redirect_stdout
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "runner"))

from providers import gemini


class NetworkRetry(unittest.TestCase):
    ERRORS = [urllib.error.URLError("no route to host"), TimeoutError("timed out"),
              ConnectionResetError("connection reset"), http.client.IncompleteRead(b"half")]

    def ask(self, *outcomes):
        """Ask Gemini with each connection attempt mocked. Nothing is sent and nothing sleeps."""
        with mock.patch.dict(os.environ, {"GEMINI_API_KEY": "test"}), \
                mock.patch("urllib.request.urlopen", side_effect=outcomes) as self.urlopen, \
                mock.patch("time.sleep") as self.sleep, redirect_stdout(io.StringIO()):
            return gemini("model", "prompt")

    def waits(self):
        return [call.args[0] for call in self.sleep.call_args_list]

    def answer(self):
        data = {"candidates": [{"content": {"parts": [{"text": "hello"}]}}]}
        return io.BytesIO(json.dumps(data).encode())

    def test_network_errors_are_retried(self):
        for error in self.ERRORS:
            with self.subTest(type(error).__name__):
                self.assertEqual(self.ask(error, self.answer()), "hello")
                self.assertEqual(self.waits(), [20])

    def test_an_error_while_reading_the_reply_is_retried(self):
        broken = mock.MagicMock()
        broken.__enter__.return_value.read.side_effect = TimeoutError("timed out")
        broken.__exit__.return_value = False
        self.assertEqual(self.ask(broken, self.answer()), "hello")

    def test_the_last_attempt_can_still_succeed(self):
        self.assertEqual(self.ask(*self.ERRORS[:3], self.answer()), "hello")
        self.assertEqual(self.waits(), [20, 40, 60])

    def test_stops_only_after_the_last_attempt(self):
        with self.assertRaisesRegex(SystemExit, "network or timeout"):
            self.ask(*[urllib.error.URLError("no route to host")] * 4)
        self.assertEqual(self.urlopen.call_count, 4)
        self.assertEqual(self.waits(), [20, 40, 60])


if __name__ == "__main__":
    unittest.main()
