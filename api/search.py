#!/usr/bin/env python3
"""Lists every path OpenRouter's documentation names and the table has no command for, and every method it
gives such a path that the table doesn't.

  curl -fsSL -o llms-full.txt https://openrouter.ai/docs/llms-full.txt
  python3 -I search.py operations.jsonl guides.json llms-full.txt [--all]

It takes each word that looks like a path on each line of the whole file: after a method, after
openrouter.ai, after a base address in code, or alone. It drops what the table or guides.json
knows, then sorts the rest. A path is one of the API's if it follows a method or a base address,
or starts with /api/. Those are printed one by one. The others (pages of the website, models,
files, slash commands) are counted, and printed with --all.
"""
import collections, functools, json, re, sys

rows = [json.loads(line) for line in open(sys.argv[1])]
guides = json.load(open(sys.argv[2]))
lines = open(sys.argv[3]).read().split("\n")
source = next((i for i, line in enumerate(lines) if line.startswith("Source: https://openrouter.ai/docs/")), None)
if not lines[0].startswith("# OpenRouter") or source is None or not any(line.strip() for line in lines[source + 1:]):
    sys.exit("expected OpenRouter documentation with source pages and content in llms-full.txt")
HOLE = re.compile(r"\$?\{+[^}]*\}+|<[^>]+>|:[A-Za-z_]\w*|\$[A-Z_a-z]\w*")
METHOD = re.compile(r"GET|POST|PUT|PATCH|DELETE|HEAD|OPTIONS|TRACE")
WORD = re.compile(
    r"(?P<before>(?:" + METHOD.pattern + r")[\s|*\"'\x60]+(?:https?://openrouter\.ai)?|(?:https?|wss)://(?:[\w-]+\.)?openrouter\.ai"
    r"|(?:\}|BASE\w*|base\w*|URL\w*)[\"'\x60]?\s*\+?\s*[\"'\x60]?|(?<![\w./~@$%-]))"
    r"(?P<path>/[A-Za-z0-9_{$<:][\w{}$:.<>*?=&%,-]*(?:/[\w{}$:.<>*?=&%,-]+)*)")


def plain(path):
    path = HOLE.sub("{}", path).split("?")[0].rstrip("/.,:;*")
    return re.sub(r"^(?:/api)?/(?:v1|beta)(?=/)", "", path)


@functools.lru_cache(maxsize=512)
def route(known):
    return re.compile(re.escape(known).replace(r"\{\}", "[^/]+"))


table = collections.defaultdict(set)
for r in rows:
    table[plain(r["path"])].add(r["method"])
none = {(p.split(" ")[0], plain(p.split(" ")[1])) for p in guides["no_command"] if " " in p}
known = set(table) | {plain(p) for p in guides["no_command"] if " " not in p}


def lacks(method, path):
    if (method, path) in none:
        return False
    if path in table:
        return method not in table[path]
    matches = (one for one in table if route(one).fullmatch(path))
    best = min(matches, key=lambda one: one.count("{}"), default=None)
    return best is not None and method not in table[best]


ours, others, page = collections.defaultdict(list), collections.Counter(), ""
elsewhere, explained = collections.Counter(), collections.Counter()
for number, line in enumerate(lines, 1):
    if line.startswith("Source: "):
        page = line[8:].removeprefix("https://openrouter.ai/docs/")
    for word in WORD.finditer(line):
        before, path = word["before"], plain(word["path"])
        method = METHOD.match(before)
        if method and lacks(method[0], path):
            ours[f"{method[0]} {word['path']}"].append((number, page))
            continue
        if not path or path.startswith("/docs/") or path in ("/api", "/api/v1", "/v1") or any(route(k).fullmatch(path) for k in known):
            continue
        if any(re.fullmatch(p, page) for p in guides["other_servers"]):
            elsewhere[page] += 1
        elif any(re.fullmatch(p, path) for p in guides["not_routes"]):
            explained[path] += 1
        elif re.match(r"/api/", word["path"]) or re.match(r"[A-Z]+\b", before) or before.startswith(("}", "BASE", "base", "URL")):
            ours[(method[0] + " " if method else "") + word["path"]].append((number, page))
        else:
            others[path] += 1
print(f"{len(lines)} lines, {len(known)} known paths, {len(ours)} unknown API paths, {len(explained)} explained in guides.json, "
      f"{len(others)} other words, {sum(elsewhere.values())} on pages about other servers")
for path, at in sorted(ours.items()):
    print(f"Unreviewed write, check guides.json and review.tsv: {path}  x{len(at)}  line {at[0][0]}  {at[0][1]}  {lines[at[0][0] - 1].strip()[:110]}")
if "--all" in sys.argv:
    print("\n".join(f"{n:4} {p}" for p, n in sorted(others.items())))
sys.exit(1 if ours else 0)
