import io
import json
import unittest
from email.message import Message
from unittest.mock import patch

from schema import matches
from stream import measure


EXPECTED = ("all", (("any", (("visible", "Display"), ("visible", "Screen"))), ("visible", "Settings")))
STEP = {"title": "Open settings", "root": 1, "nodes": [
    {"id": 1, "kind": "all", "children": [2, 3], "name": ""},
    {"id": 2, "kind": "visible", "children": [], "name": "Settings"},
    {"id": 3, "kind": "any", "children": [4, 5], "name": ""},
    {"id": 4, "kind": "visible", "children": [], "name": "Display"},
    {"id": 5, "kind": "visible", "children": [], "name": "Screen"},
]}


def sse(*events):
    class Response(io.BytesIO):
        status = 200
        headers = Message()

    Response.headers["Content-Type"] = "text/event-stream; charset=utf-8"
    return Response(b"".join(
        b"data: " + (event if isinstance(event, bytes) else json.dumps(event).encode()) + b"\n\n"
        for event in events
    ))


class ProbeTests(unittest.TestCase):
    def test_openai_stream_accepts_recursive_condition(self):
        condition = {"type": "all", "of": [
            {"type": "visible", "name": "Settings"},
            {"type": "any", "of": [
                {"type": "visible", "name": "Display"},
                {"type": "visible", "name": "Screen"},
            ]},
        ]}
        plan = json.dumps({"steps": [{"title": "Open settings", "success": condition}]})
        with patch("stream.urllib.request.build_opener") as opener:
            opener.return_value.open.return_value = sse(
                {"choices": [{"delta": {"content": plan[:-2]}}]},
                {"choices": [{"delta": {"content": plan[-2:]}, "finish_reason": "stop"}]},
                b"[DONE]",
            )
            result = measure(None, (EXPECTED,), flat=False)
        self.assertTrue(result["accepted"])
        self.assertIsNotNone(result["first_step_ms"])

    def test_flat_condition_is_validated_as_a_tree(self):
        self.assertTrue(matches(STEP, EXPECTED, flat=True))
        bad = json.loads(json.dumps(STEP))
        bad["nodes"][2]["children"].append(1)
        self.assertFalse(matches(bad, EXPECTED, flat=True))
        bad["nodes"][2]["children"] = [4, 9]
        self.assertFalse(matches(bad, EXPECTED, flat=True))

    def test_early_step_and_complete_plan_are_separate(self):
        prefix = '{"steps":[' + json.dumps(STEP)
        early = {"type": "content_block_delta", "delta": {"text": prefix}}
        more = {"type": "content_block_delta", "delta": {"text": "] }"}}
        stop = {"type": "message_delta", "delta": {"stop_reason": "end_turn"}}
        done = {"type": "message_stop"}
        with patch("stream.urllib.request.build_opener") as opener:
            opener.return_value.open.return_value = sse(early, more, stop, done)
            result = measure(None, (EXPECTED,), flat=True)
            self.assertTrue(result["accepted"])
            self.assertIsNotNone(result["first_step_ms"])
            self.assertIsNotNone(result["end_ms"])
            opener.return_value.open.return_value = sse(early, more, stop)
            result = measure(None, (EXPECTED,), flat=True)
        self.assertIsNotNone(result["first_step_ms"])
        self.assertFalse(result["accepted"])
        self.assertEqual(result["error"], "incomplete_stream")


if __name__ == "__main__":
    unittest.main()
