import json
import re
import time
import urllib.error
import urllib.request

from schema import matches


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


def events(response, started):
    data = []
    for line in response:
        if time.monotonic() - started > 60:
            raise TimeoutError
        line = line.rstrip(b"\r\n")
        if line.startswith(b"data:"):
            data.append(line[5:].lstrip(b" "))
        elif not line and data:
            payload = b"\n".join(data)
            if payload == b"[DONE]":
                yield {"type": "done"}
                return
            yield json.loads(payload)
            data.clear()


def measure(request, expected, flat):
    started = time.monotonic()
    result = {"http": None, "model": None, "first_step_ms": None, "end_ms": None,
              "stop": None, "accepted": False, "error": None}
    content = ""
    try:
        opener = urllib.request.build_opener(NoRedirect())
        with opener.open(request, timeout=30) as response:
            result["http"] = response.status
            if response.headers.get_content_type() != "text/event-stream":
                result["error"] = "not_sse"
                return result
            for event in events(response, started):
                elapsed = round((time.monotonic() - started) * 1000)
                kind = event.get("type")
                if kind in ("done", "message_stop"):
                    result["end_ms"] = elapsed
                    break
                if event.get("error"):
                    error = event["error"]
                    result["error"] = error.get("code") or error.get("type") or "stream_error"
                    break
                if kind == "message_start":
                    result["model"] = event["message"].get("model")
                if event.get("model"):
                    result["model"] = event["model"]
                if kind == "message_delta":
                    result["stop"] = event.get("delta", {}).get("stop_reason")
                if kind == "content_block_delta":
                    content += event.get("delta", {}).get("text") or ""
                if event.get("choices"):
                    choice = event["choices"][0]
                    result["stop"] = choice.get("finish_reason") or result["stop"]
                    content += choice.get("delta", {}).get("content") or ""
                if result["first_step_ms"] is None and (start := re.match(r'\s*\{\s*"steps"\s*:\s*\[\s*', content)):
                    try:
                        step, _ = json.JSONDecoder().raw_decode(content, start.end())
                    except ValueError:
                        continue
                    if matches(step, expected[0], flat):
                        result["first_step_ms"] = elapsed
    except urllib.error.HTTPError as error:
        result["http"] = error.code
        result["error"] = f"http_{error.code}"
        try:
            detail = json.loads(error.read(4096)).get("error") or {}
            result["error"] = detail.get("code") or detail.get("type") or result["error"]
        except (ValueError, AttributeError, OSError):
            pass
        return result
    except (TimeoutError, urllib.error.URLError, OSError):
        result["error"] = "transport_timeout_or_error"
        return result
    except (ValueError, AttributeError, TypeError):
        result["error"] = "invalid_sse"
        return result
    if result["end_ms"] is None:
        result["error"] = result["error"] or "incomplete_stream"
        return result
    try:
        plan = json.loads(content)
        steps = plan.get("steps") if isinstance(plan, dict) and set(plan) == {"steps"} else None
        result["accepted"] = (isinstance(steps, list) and len(steps) == len(expected)
                              and result["stop"] == ("end_turn" if flat else "stop")
                              and all(matches(step, condition, flat) for step, condition in zip(steps, expected)))
    except (ValueError, RecursionError):
        pass
    if not result["accepted"]:
        result["error"] = "invalid_plan"
    return result
