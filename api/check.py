#!/usr/bin/env python3
import argparse
import http.client
import json
from pathlib import Path
import shlex
import subprocess
import sys
import tempfile
import urllib.request

API = Path(__file__).resolve().parent
LIMIT = 32 * 1024 * 1024
AGENT = "dekopon-provider-openrouter-admin/1.0 (OpenAPI and guide comparison)"


def page(source, name, folder):
    url = "https://openrouter.ai/" + name
    path = folder / Path(name).name
    try:
        if source:
            stream = (source / path.name).open("rb")
        else:
            request = urllib.request.Request(url, headers={"User-Agent": AGENT})
            stream = urllib.request.urlopen(request, timeout=45)
        with stream:
            data = stream.read(LIMIT + 1)
            if len(data) > LIMIT:
                raise ValueError(f"exceeds {LIMIT} bytes")
            if not source and stream.length:
                raise ValueError(f"incomplete download, missing {stream.length} bytes")
        if not data.strip():
            raise ValueError("empty file")
        if data.lstrip().startswith(b"<"):
            raise ValueError("received HTML or XML")
        path.write_bytes(data)
    except (OSError, ValueError, http.client.HTTPException) as error:
        sys.exit(f"Cannot read {source / path.name if source else url}: {error}")
    return path


def unique(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"duplicate table key: {key}")
        result[key] = value
    return result


def table(path):
    rows = {}
    for line in path.read_text().splitlines():
        row = json.loads(line, object_pairs_hook=unique)
        name = f"{row['method']} {row['path']}"
        if name in rows:
            raise ValueError(f"duplicate operation in {path}: {name}")
        if not isinstance(row.get("hide"), list) or not isinstance(row.get("args"), list):
            raise ValueError(f"expected hide and args lists for {name} in {path}")
        rows[name] = row
    if not rows:
        raise ValueError(f"{path} is empty")
    return rows


def flags(name, args):
    result = {}
    for arg in args:
        label = "--" + arg["flag"] if "flag" in arg else "path " + arg["name"]
        if label in result:
            raise ValueError(f"{name} duplicate argument {label}")
        result[label] = arg
    return result


def compare(before, after):
    hidden, changes, descriptions = [], [], []
    for name in sorted(before.keys() | after.keys()):
        old, new = before.get(name, {}), after.get(name, {})
        if not old or not new:
            changes.append(f"{'Added' if new else 'Removed'} {name}")
            if (old or new)["hide"]:
                hidden.append(f"{name} hide: {old.get('hide', [])} -> {new.get('hide', [])}")
            continue
        left, right = flags(name, old.pop("args")), flags(name, new.pop("args"))
        if left.keys() == right.keys() and list(left) != list(right):
            changes.append(f"{name} argument order: {list(left)} -> {list(right)}")
        for flag in sorted(left.keys() ^ right.keys()):
            changes.append(f"{name} {'added' if flag in right else 'removed'} {flag}")
        pairs = [(name, old, new)]
        pairs.extend((f"{name} {f}", left[f], right[f]) for f in left if f in right)
        for label, a, b in pairs:
            for key in sorted(a.keys() | b.keys()):
                if key in a and key in b and json.dumps(a[key], sort_keys=True) == json.dumps(b[key], sort_keys=True):
                    continue
                if key == "about" and isinstance(a.get(key, ""), str) and isinstance(b.get(key, ""), str):
                    descriptions.append(f"{label} about changed (description only)")
                else:
                    reports = hidden if key == "hide" else changes
                    reports.append(f"{label} {key}: {a.get(key, '<absent>')} -> {b.get(key, '<absent>')}")
    if hidden:
        print("Review the operator's settings for hidden answer fields first.")
    for line in hidden + changes + descriptions:
        print(line)
    return bool(hidden or changes)


def run(folder, script, *args):
    return subprocess.run([sys.executable, "-I", API / script, *args], cwd=folder,
                          stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=120)


def check(source, folder):
    spec = page(source, "openapi.json", folder)
    docs = page(source, "docs/llms-full.txt", folder)
    rows = folder / "operations.jsonl"
    guides = API / "guides.json"
    build = run(folder, "operations.py", spec, guides, API / "review.tsv", rows, "ENDPOINTS.md")
    if not rows.exists():
        sys.exit(build.stdout or "operations.py produced no table")
    changed = compare(table(API / rows.name), table(rows))
    print(build.stdout, end="")
    search = run(folder, "search.py", rows, guides, docs)
    print(search.stdout, end="")
    if changed or build.returncode or search.returncode:
        print("Review api/review.tsv and api/guides.json, then regenerate with")
        if source:
            filename = shlex.quote(str(source / spec.name))
        else:
            print(f"curl -fsSL -A '{AGENT}' https://openrouter.ai/openapi.json | \\")
            filename = "/dev/stdin"
        print(f"python3 -I api/operations.py {filename} api/guides.json api/review.tsv api/operations.jsonl api/ENDPOINTS.md")
        return 1
    return 0


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="Compare OpenRouter's published API with the reviewed table.")
    parser.add_argument("folder", type=Path, nargs="?", help="use saved openapi.json and llms-full.txt")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as work:
        try:
            sys.exit(check(args.folder, Path(work)))
        except (OSError, ValueError, KeyError, TypeError, subprocess.TimeoutExpired) as error:
            sys.exit(f"OpenRouter comparison failed: {error}")
