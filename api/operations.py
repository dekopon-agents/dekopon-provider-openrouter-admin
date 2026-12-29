#!/usr/bin/env python3
"""Builds operations.jsonl and ENDPOINTS.md from OpenRouter's published description.

  curl -fsSL -o openapi.json https://openrouter.ai/openapi.json
  python3 -I operations.py openapi.json guides.json review.tsv operations.jsonl ENDPOINTS.md

guides.json adds what only OpenRouter's guides publish, in the description's own form.
review.tsv adds what neither says: each operation's command, other names for it, whether it
reads or writes, the kind of key, marks, and what's easy to get wrong. An operation it doesn't
list gets a name made from its path, counts as a write, and is printed, so a new one is never
allowed by accident.
"""
import hashlib, json, re, sys

METHODS = ("get", "post", "put", "patch", "delete", "head", "options", "trace")
SHARED = ("json", "all", "param", "header", "body", "help", "http-referer", "x-openrouter-title",
          "x-openrouter-categories", "x-openrouter-app-visibility")
SENT_AS = {"application/json": "json", "multipart/form-data": "multipart", "application/x-www-form-urlencoded": "form"}
PEOPLE = {"email", "first_name", "last_name", "login", "slack_user_id", "user_id", "creator_user_id", "assigned_by",
          "member_ids", "overridden_member_ids", "allowed_user_ids", "external_user", "user"}
# Fields of an answer that hold a secret, or may show part of one: the first anywhere, the second in the settings of a
# place OpenRouter sends traces to. OpenRouter covers those itself, but doesn't say how much of each.
SECRET = {"accesstoken", "apikey", "authorization", "clientsecret", "downloadurl", "password", "privatekey",
          "refreshtoken", "secret", "secretaccesskey", "secretkey", "sessiontoken"}
SETTING = {"accesskeyid", "dsn", "headers", "licensekey", "serviceaccountjson", "spacekey", "token"}


def unique(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            sys.exit(f"duplicate JSON key: {key}")
        result[key] = value
    return result


raw = open(sys.argv[1], "rb").read()
if not raw.strip():
    sys.exit("openapi.json is empty")
if raw.lstrip().startswith(b"<"):
    sys.exit("openapi.json contains HTML or XML instead of JSON")
try:
    doc = json.loads(raw, object_pairs_hook=unique)
except ValueError as error:
    sys.exit(f"invalid openapi.json: {error}")
if (not isinstance(doc, dict) or not isinstance(doc.get("openapi"), str) or not doc["openapi"].startswith("3.")
        or not isinstance(doc.get("info"), dict) or doc["info"].get("title") != "OpenRouter API"
        or not isinstance(doc.get("paths"), dict) or not doc["paths"]):
    sys.exit("expected an OpenRouter API description with nonempty paths in openapi.json")
if not isinstance(doc.get("components"), dict) or not isinstance(doc["components"].get("schemas"), dict):
    sys.exit("expected components.schemas in openapi.json")
guides = json.load(open(sys.argv[2]), object_pairs_hook=unique)
schemas = doc["components"]["schemas"]
params = doc["components"].get("parameters", {})


def follow(node, table=schemas):
    seen = set()
    while isinstance(node, dict) and "$ref" in node:
        if node["$ref"] in seen:
            sys.exit(f"circular reference: {node['$ref']}")
        seen.add(node["$ref"])
        node = table[node["$ref"].rsplit("/", 1)[-1]]
    return node


def branches(node, depth=0):
    """The node and everything it is joined from or may be instead."""
    if "$ref" in node:
        yield from branches(follow(node), depth)
    yield node
    if depth < 6:
        for key in ("allOf", "anyOf", "oneOf"):
            for part in node.get(key, []):
                yield from branches(part, depth + 1)


def fields(node):
    found = {}
    for part in branches(node):
        for name, value in part.get("properties", {}).items():
            found.setdefault(name, value)
    return found


def returned(node, path=(), seen=()):
    """Every field an answer can hold: its path and its description."""
    if path:
        yield path, node.get("description") or ""
    if "$ref" in node and node["$ref"] not in seen:
        yield from returned(follow(node), path, seen + (node["$ref"],))
    for key in ("allOf", "anyOf", "oneOf"):
        for part in node.get(key, []):
            yield from returned(part, path, seen)
    for name, value in node.get("properties", {}).items():
        yield from returned(value, path + (name,), seen)
    if isinstance(node.get("items"), dict):
        yield from returned(node["items"], path, seen)


def required(node):
    """Required whichever branch is taken."""
    need = set(node.get("required", []))
    if "$ref" in node:
        need |= required(follow(node))
    for part in node.get("allOf", []):
        need |= required(part)
    for key in ("anyOf", "oneOf"):
        if node.get(key):
            need |= set.intersection(*(required(part) for part in node[key]))
    return need


def kinds(node):
    out = set()
    for part in branches(node):
        kind = part.get("type")
        out |= set(kind if isinstance(kind, list) else [kind] if kind else [])
    return out


def choices(node):
    out = []
    for part in branches(node):
        for value in part.get("enum", []) + ([part["const"]] if "const" in part else []):
            if value is not None and value not in out:
                out.append(value)
        if not out and "items" in part and kinds(part["items"]) - {"null"} == {"string"}:
            out = choices(part["items"])
    return out


def kind_of(node):
    if any(part.get("format") == "binary" for part in branches(node)):
        return "file"
    found = kinds(node) - {"null"}
    if len(found) == 1:
        kind = found.pop()
        if kind == "array":
            for part in branches(node):
                if "items" in part and kinds(part["items"]) - {"null"} == {"string"}:
                    return "strings"
            return "json"
        return "json" if kind == "object" else kind
    if found == {"integer", "number"}:
        return "number"
    return "text-or-json" if "string" in found else "json"


def shape(node, most=2, depth=0, seen=()):
    """A value's form in a few words: `most` levels of it for help, or all of it."""
    if "$ref" in node:
        if node["$ref"] in seen:
            return node["$ref"].rsplit("/", 1)[-1] + " again"
        seen += (node["$ref"],)
    kind = kind_of(node)
    if kind == "strings":
        return "[string]"
    if kind not in ("json", "text-or-json"):
        options = choices(node)
        return "|".join(map(str, options[:8] if most == 2 else options)) if options else kind
    if depth > most:
        return "…"
    text = "string or " if kind == "text-or-json" else ""
    if most > 2:
        # All of it keeps each alternative apart; help joins them into one.
        ways = [w for key in ("anyOf", "oneOf") for w in follow(node).get(key, []) if kinds(w) & {"object", "array"}]
        if len(ways) > 1:
            return text + " or ".join(dict.fromkeys(shape(w, most, depth, seen) for w in ways))
    inside = fields(node)
    if inside:
        need = required(node)
        parts = [n + ("" if n in need else "?") + ": " + shape(v, most, depth + 1, seen) for n, v in inside.items()]
        # A map with one field for each company says so once.
        if len(parts) > 40 and len({p.split(": ", 1)[1] for p in parts}) == 1:
            return text + "{NAME: " + parts[0].split(": ", 1)[1] + "} for " + ", ".join(n for n in inside) if most > 2 else text + "{NAME: …}"
        return text + "{" + ", ".join(parts[:12] if most == 2 else parts) + (", …" if most == 2 and len(parts) > 12 else "") + "}"
    for part in branches(node):
        if isinstance(part.get("items"), dict):
            return text + "[" + shape(part["items"], most, depth + 1, seen) + "]"
    return text + "json"


def words(text, limit):
    text = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", text or "")
    said = ""
    for sentence in re.split(r"(?<=[.!?]) (?=[A-Z\x60])", " ".join(text.split())):
        if said and len(said) + len(sentence) >= limit:
            break
        said = f"{said} {sentence}".strip()
    return said if len(said) <= limit else said[: limit - 1].rsplit(" ", 1)[0] + "…"


def flag(name):
    if "-" in name:
        return name.lower()
    return re.sub(r"[^a-z0-9]+", "-", re.sub(r"([a-z])([A-Z])", r"\1-\2", name).lower()).strip("-")


def argument(name, where, node, needed, about):
    node = node or {}
    out = {"name": name, "in": where, "kind": kind_of(node)}
    if needed:
        out["required"] = True
    options = choices(node)
    if options and "json" not in out["kind"]:
        out["choices"] = options
    if "json" in out["kind"]:
        form = shape(node)
        out["shape"] = form if len(form) <= 400 else form[:399] + "…"
        whole = shape(node, 12)
        if whole != out["shape"]:
            out["whole"] = whole
    if "null" in kinds(node):
        out["null"] = True
    about = words(about or node.get("description") or follow(node).get("description"), 220)
    if about:
        out["about"] = about
    return out


def answer(operation):
    """What comes back: the content types and the names a reader meets first."""
    for code, reply in sorted(operation["responses"].items()):
        if code.startswith("2"):
            types = list(reply.get("content", {}))
            body = reply.get("content", {}).get("application/json", {}).get("schema")
            if body is None:
                return types, "", []
            top = fields(body)
            data = top.get("data")
            if data is None:
                return types, "object", list(top)
            for part in branches(data):
                if "items" in part:
                    return types, "list", list(fields(part["items"]))
            return types, "data", list(fields(data)) + [n for n in top if n != "data"]
    return [], "", []


def body_like(like):
    """A body the guides describe as another operation's, give or take a field."""
    whole = doc["paths"][like["path"]]["post"]["requestBody"]["content"]["application/json"]["schema"]
    if len(like) == 1:
        return whole
    kept = {n: v for n, v in fields(whole).items() if n not in like["without"]}
    return {"type": "object", "properties": {**like["with"], **kept}, "required": like["required"]}


review, trouble = {}, []
for number, line in enumerate(open(sys.argv[3]), 1):
    if line.strip() and not line.startswith("#"):
        columns = line.rstrip("\n").split("\t")
        if len(columns) != 8 or not all(column.strip() for column in columns):
            trouble.append(f"review.tsv line {number}: expected eight nonempty columns")
            continue
        method, path, command, access, key, marks, also, note = columns
        if (method, path) in review:
            trouble.append(f"duplicate review.tsv row: {method} {path}")
            del review[method, path]
            continue
        if access not in ("read", "write") or key not in ("ordinary", "management", "either", "browser", "none"):
            trouble.append(f"invalid review.tsv row: {method} {path}")
            continue
        dash = lambda text: [] if text == "-" else text.split(",")
        review[method, path] = (command, access, key, dash(marks), dash(also), "" if note == "-" else note)

described, rows, guide_only = {}, [], set()
for path, item in doc["paths"].items():
    if not path.startswith("/") or not isinstance(item, dict):
        sys.exit(f"invalid path in openapi.json: {path}")
    for method, operation in item.items():
        if method in METHODS:
            if not isinstance(operation, dict) or not isinstance(operation.get("responses"), dict) or not operation["responses"]:
                missing = " (unreviewed write, add to review.tsv)" if (method.upper(), path) not in review else ""
                sys.exit(f"invalid responses in openapi.json for {method.upper()} {path}{missing}")
            described[method.upper(), path] = (operation, item)
if not described:
    sys.exit("openapi.json contains no operations")
for path, item in guides["paths"].items():
    for method, operation in item.items():
        if (method.upper(), path) in described:
            trouble.append(f"now in the description, so take it out of guides.json: {method.upper()} {path}")
            continue
        like = operation.pop("x-body-like", None)
        if like and ("POST", like["path"]) not in described:
            trouble.append(f"guides.json needs the missing body of POST {like['path']} for {method.upper()} {path}")
        elif like:
            operation["requestBody"] = {"content": {"application/json": {"schema": body_like(like)}}}
        described[method.upper(), path] = (operation, item)
        guide_only.add((method.upper(), path))
for header in guides["headers"]:
    for path in header["on"]:
        method = "GET" if ("GET", path) in described else "POST"
        if (method, path) not in described:
            trouble.append(f"guides.json header {header['name']} has no operation at {path}")
            continue
        described[method, path][0].setdefault("parameters", []).append({**header, "in": "header"})
for (method, path), (operation, item) in described.items():
    if (method, path) in review:
        command, access, key, marks, also, note = review[method, path]
        marks = list(marks)
    else:
        verb = {"POST": "create", "PUT": "set", "PATCH": "update"}.get(method, method.lower())
        command = " ".join([flag(s) for s in path.split("/") if s and s[0] != "{"] + [verb])
        access, key, marks, also, note = "write", "unknown", ["unreviewed"], [], ""
        trouble.append(f"unreviewed write: {method} {path} -> {command}. Add a row to review.tsv")
    args = []
    for p in list(item.get("parameters", [])) + list(operation.get("parameters", [])):
        p = follow(p, params)
        if p["in"] == "header" and flag(p["name"]) in SHARED:
            continue
        if p["in"] == "query" and (p.get("style", "form") != "form" or p.get("explode") is False):
            trouble.append(f"a query value sent in a way the runner doesn't know: {method} {path} {p['name']}")
        args.append(argument(p["name"], p["in"], p.get("schema"), p.get("required"), p.get("description")))
    # The path's own order, which is the order people type them in.
    order = re.findall(r"{([^}]*)}", path)
    args.sort(key=lambda a: order.index(a["name"]) if a["in"] == "path" else len(order))
    sends, bodies = [], operation.get("requestBody", {}).get("content", {})
    for media, content in bodies.items():
        way = SENT_AS.get(media)
        if way is None:
            trouble.append(f"a body the runner can't send: {method} {path} {media}")
            continue
        inside = fields(content["schema"])
        if way == "multipart" and any(kinds(v) == {"array"} and not n.endswith("[]") for n, v in inside.items()):
            trouble.append(f"a list in a form without []: {method} {path}")
        # The runner repeats NAME[] in a form where JSON has a list; the command has one flag for both.
        inside = {n.removesuffix("[]"): v for n, v in inside.items()}
        need = [n.removesuffix("[]") for n in inside if n in required(content["schema"])]
        sends.append({"as": way, "need": need})
        for name, value in inside.items():
            known = [a for a in args if a["name"] == name and a["in"] == "body"]
            if known:
                known[0].pop("only", None)
                continue
            args.append(argument(name, "body", value, name in need and len(bodies) == 1, None))
            if len(bodies) > 1:
                args[-1]["only"] = way
    taken = set(SHARED)
    for a in args:
        if a["in"] == "path":
            continue
        a["flag"] = flag(a["name"])
        if a["flag"] in taken:
            a["flag"] = a["in"] + "-" + a["flag"]
        if a["flag"] in taken:
            trouble.append(f"two flags with one name: {method} {path} --{a['flag']}")
        taken.add(a["flag"])
    types, form, names = answer(operation)
    if (method, path) in guide_only:
        base = "" if path.startswith("/api/") else "/api/v1"
        marks.append("guide-only")
    else:
        base = (item.get("servers") or operation.get("servers") or doc["servers"])[0]["url"].replace("https://openrouter.ai", "")
    # What to hide and who is named come from the answer itself, so a new field can't be missed by hand.
    hide = [m.split("=")[1] for m in marks if m.startswith("gives-secret=")]
    told_by_guides = [m.split("=")[1] for m in marks if m.startswith("link=")]
    if told_by_guides:
        marks = [m for m in marks if not m.startswith("link=")] + ["open-link"]
    returned_fields = set()
    for code, reply in operation["responses"].items():
        if code.startswith("2"):
            for content in reply.get("content", {}).values():
                for where, about in returned(content.get("schema", {})):
                    dotted = ".".join(where)
                    returned_fields.add(dotted)
                    bare = re.sub("[^a-z0-9]", "", where[-1].lower())
                    if bare in ("signedurl", "signedurls", "presignedurl", "presignedurls") or re.search(
                            r"\b(?:pre-?)?signed (download )?(urls?|links?)\b|signed and time-limited|treat it like a secret", about, re.I):
                        if "open-link" not in marks:
                            marks.append("open-link")
                        if dotted not in hide:
                            hide.append(dotted)
                    secret = bare in SECRET or "config" in where and bare in SETTING
                    if f"gives-secret={dotted}" not in marks and (secret or re.search(
                            r"^(?:(?:the|an?|your) )?(?:client secret|secret (?:key|value)|private key|access token|refresh token)\b", about, re.I)):
                        marks += [] if "masked-secret" in marks else ["masked-secret"]
                        hide += [] if dotted in hide else [dotted]
                    if (where[-1] in PEOPLE or where[-1].endswith("_by") and "user id" in about.lower()) and "people" not in marks:
                        marks.append("people")
    for path_ in hide:
        if path_ not in returned_fields:
            trouble.append(f"no such field to hide: {method} {path} {path_}")
    hide.extend(field for field in told_by_guides if field not in hide)
    row = {"command": command, "also": also, "method": method, "path": base + path, "access": access, "key": key,
           "marks": sorted(marks), "about": words(operation.get("summary"), 160), "note": note, "args": args,
           "sends": sends, "hide": hide, "answers": types, "form": form, "fields": names}
    queries = [a["name"] for a in args if a["in"] == "query"]
    turns = [n for n in ("offset", "cursor", "after") if n in queries]
    if turns:
        row["turns"] = turns[0]
    told = " ".join([operation.get("description") or ""] + [p.get("description") or "" for p in operation.get("parameters", []) if "$ref" not in p])
    if method == "GET" and form == "list" and "workspace_id" in queries and re.search(r"default workspace", told) and path != "/activity":
        row["one_workspace"] = True
    rows.append(row)
for (method, path), (command, *_) in review.items():
    if (method, path) not in described:
        trouble.append(f"gone from the description: {method} {path} ({command})")
rows.sort(key=lambda r: r["command"])
names = [r["command"] for r in rows]
every = names + [other for r in rows for other in r["also"]]
trouble += [f"two operations with one command: {n}" for n in sorted({n for n in every if every.count(n) > 1})]
for r in rows:
    if any(other.startswith(r["command"] + " ") for other in names):
        trouble.append(f"a command that is also a group: {r['command']}")

with open(sys.argv[4], "w") as out:
    for r in rows:
        out.write(json.dumps(r, ensure_ascii=False, separators=(",", ":")) + "\n")

SAY = {"money": "spends money", "text": "prompt, answer or file text", "people": "personal data",
       "masked-secret": "may show part of a secret; we hide it",
       "open-link": "returns a link that opens without a key; we hide it", "quote": "answers with a request for payment",
       "elsewhere": "the file is on another host", "get-that-writes": "a GET that creates what it reads",
       "test-request": "can send a live test request to your endpoint", "retired": "retired: always answers 410",
       "person": "a step of a person's sign-in; the command says why it refuses",
       "guide-only": "in the guides, not in the description", "unreviewed": "nobody has classed it yet"}


def say(mark):
    kind, _, where = mark.partition("=")
    if kind == "takes-secret":
        return f"`{where}` is a secret, so the command refuses it"
    return f"returns a secret (`{where}`); we hide it" if kind == "gives-secret" else SAY[mark]


def cell(text):
    return text.replace("|", "\\|") or "–"


count = lambda test: sum(1 for r in rows if test(r))
has = lambda mark: count(lambda r: any(m.split("=")[0] == mark for m in r["marks"]))
listed = [r for r in rows if "guide-only" not in r["marks"]]
with open(sys.argv[5], "w") as out:
    out.write(f"""# Every OpenRouter operation

Made by \x60operations.py\x60 from \x60https://openrouter.ai/openapi.json\x60, SHA-256 \x60{hashlib.sha256(raw).hexdigest()}\x60, with \x60guides.json\x60 and \x60review.tsv\x60. Don't edit it by hand.

**{len(rows)} operations**: {len(listed)} in the description and {len(rows) - len(listed)} only in OpenRouter's guides. {count(lambda r: r['access'] == 'read')} read and {count(lambda r: r['access'] == 'write')} write. {has('money')} spend money, {has('gives-secret')} return a new secret, {has('takes-secret')} can be sent one, {has('open-link')} return a link that opens without a key, {has('text')} can return prompt, answer or file text, and {has('people')} return personal data.

- **Command**: after \x60openrouter\x60. Capitals are typed in place, in that order. The action is \x60openrouter-admin.\x60 and the same words joined by dots. "Also" is another name for it.
- **Flags**: \x60*\x60 is required. {{}} takes JSON. \x60+\x60 is sent once for each value. Every command also takes \x60--json\x60, \x60--param NAME=VALUE\x60 and \x60--header NAME=VALUE\x60 for what the table doesn't know yet, \x60--body JSON\x60, and the headers that credit an app: \x60--http-referer\x60, \x60--x-openrouter-title\x60, \x60--x-openrouter-categories\x60 and \x60--x-openrouter-app-visibility\x60. A list in pages takes \x60--all\x60.
- **Key**: \x60management\x60 needs a management key. \x60either\x60 takes that or an ordinary one. \x60ordinary\x60 is for the key's own workspace. OpenRouter documents a management key on one of those, speech jobs, for their status only; nobody has tried the rest. \x60none\x60 needs no key. \x60browser\x60 needs a person signed in on the website.
- **Returns**: \x60[]\x60 is a list of items with these fields.

## Named in the guides, with no command

\x60search.py\x60 reads the whole of \x60https://openrouter.ai/docs/llms-full.txt\x60 for anything that looks like a path, and prints what isn't here or explained in \x60guides.json\x60.

| Path | Why |
|---|---|
""")
    for path, why in guides["no_command"].items():
        out.write(f"| \x60{path}\x60 | {why} |\n")
    group = None
    for r in rows:
        head = r["command"].split()[0]
        if head != group:
            group = head
            out.write(f"\n## {group}\n\n| Method and path | Command | Flags | Returns | Key | | Notes |\n|---|---|---|---|---|---|---|\n")
        also = " Also " + ", ".join(f"\x60{o}\x60" for o in r["also"]) if r["also"] else ""
        typed = " ".join([r["command"]] + [flag(a["name"]).upper() for a in r["args"] if a["in"] == "path"])
        flags = " ".join("\x60--" + a["flag"] + ("{}" if "json" in a["kind"] else "") + "\x60" + ("*" if a.get("required") else "") + ("+" if a["in"] == "query" and a["kind"] == "strings" else "") for a in r["args"] if a["in"] != "path")
        shown = ", ".join(r["fields"][:16]) + (f" and {len(r['fields']) - 16} more" if len(r["fields"]) > 16 else "")
        others = [t for t in r["answers"] if t != "application/json"]
        returns = " ".join(filter(None, ["[]" if r["form"] == "list" else "", shown, "; or ".join(([""] if shown else []) + others).strip("; ") if others else ""]))
        out.write(f"| \x60{r['method']} {r['path']}\x60 | \x60{typed}\x60{also} | {cell(flags)} | {cell(returns)} | {r['key']} | **{r['access']}** | {cell('; '.join(map(say, r['marks'])))} |\n")

print(len(rows), "operations;", len(listed), "described;", "args", sum(len(r["args"]) for r in rows))
print("read", count(lambda r: r["access"] == "read"), "write", count(lambda r: r["access"] == "write"),
      {m: has(m) for m in list(SAY) + ["gives-secret"]})
if trouble:
    sys.exit("\n".join(trouble))
