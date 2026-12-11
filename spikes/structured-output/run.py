import argparse
import concurrent.futures
import json
import os
from pathlib import Path
import urllib.request

from schema import FLAT, TREE
from stream import measure


PROVIDERS = {
    "openai": ("https://api.aikeysforyou.com/v1/chat/completions", "gpt-6.1-terra", "PICK_API_KEY"),
    "anthropic": ("https://claude-n-codex.com:8443/v1/messages", "claude-sonnet-4-6", "ANTHROPIC_API_KEY"),
}
CASES = Path(__file__).with_name("cases.tsv")


def build_request(provider, key, task, names, flat):
    endpoint, model, _ = PROVIDERS[provider]
    a, b, c, d = names
    format_hint = (
        "Each step has a root ID and a list of nodes. IDs are unique per step. "
        "Groups have an empty name. Visible nodes have a name and no children."
        if flat else "Each step has a success condition. Groups list their children in of."
    )
    prompt = (
        f"Write a two-step UI plan for this task: {task}\n"
        "Give each step a brief imperative title. Use the supplied schema. "
        f"For the first step, require all of: '{a}' visible, and any of '{b}' or '{c}' visible. "
        f"For the second step, require '{d}' visible. Preserve these exact names. {format_hint}"
    )
    body = {"model": model, "messages": [{"role": "user", "content": prompt}], "stream": True}
    if provider == "anthropic":
        body.update(max_tokens=768, output_config={"format": {"type": "json_schema", "schema": FLAT if flat else TREE}})
        headers = {"x-api-key": key, "anthropic-version": "2023-06-01"}
    else:
        body.update(
            max_completion_tokens=768,
            reasoning_effort="none",
            response_format={"type": "json_schema", "json_schema": {
                "name": "plan", "strict": True, "schema": FLAT if flat else TREE,
            }},
        )
        headers = {"Authorization": f"Bearer {key}"}
    return urllib.request.Request(
        endpoint, json.dumps(body).encode(), {"Content-Type": "application/json", **headers},
    )


def run(provider, key):
    flat = provider == "anthropic"
    for row in CASES.read_text(encoding="utf-8").splitlines():
        case, task, a, b, c, d = row.split("\t")
        expected = (
            ("all", (("any", tuple(sorted((("visible", b), ("visible", c))))), ("visible", a))),
            ("visible", d),
        )
        request = build_request(provider, key, task, (a, b, c, d), flat)
        result = measure(request, expected, flat)
        print(json.dumps({
            "provider": provider, "endpoint": PROVIDERS[provider][0], "case": case,
            "schema": "flat" if flat else "recursive", "requested_model": PROVIDERS[provider][1],
            **result,
        }), flush=True)


def main():
    parser = argparse.ArgumentParser(description="Measure structured plan streaming on S2-03 fixtures.")
    parser.add_argument("--provider", choices=PROVIDERS, action="append")
    args = parser.parse_args()
    providers = list(dict.fromkeys(args.provider or PROVIDERS))
    keys = {provider: os.environ.get(PROVIDERS[provider][2]) for provider in providers}
    for provider, key in keys.items():
        if not key:
            parser.error(f"set {PROVIDERS[provider][2]}")
    with concurrent.futures.ThreadPoolExecutor(max_workers=len(keys)) as executor:
        for result in executor.map(run, keys, keys.values()):
            pass


if __name__ == "__main__":
    main()
