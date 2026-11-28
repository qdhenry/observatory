"""Build the setup screens (18, 19, 20) and add setup to the unified app.

Sources, in docs/proposals/onboarding/src:
  setup.js             SetupC, the one logic class behind every setup screen
  setup.body.html      the setup steps (screens 18 and 19, and the app's setup screen)
  interview.frag.html  one interview; used twice, for the company and for a unit
  checklist.body.html  the setup checklist (screen 20, and the app's checklist screen)
  standalone.js        the host class for a single artboard
  boards.json          the three artboards: title, first step, canvas title and height
  icons.json           new icons (SVG paths) and a few CSS rules the screens need
  patches.txt          exact edits to existing prototype files; each must match once

The build copies the prototype in PROTO to OUT, writes the three new artboards, applies
the edits, and adds the three artboards and a note to canvas.json. It stops when an edit
does not match exactly once, so it is safe to run again after the live prototype changes.

Usage, from the repository root:
  python3 docs/proposals/onboarding/tools/build_onboarding.py docs/prototype \
      docs/proposals/onboarding/src docs/proposals/onboarding/project
"""
import json
import pathlib
import re
import shutil
import sys

proto, src, out = (pathlib.Path(p) for p in sys.argv[1:4])
if out.resolve() == proto.resolve():
    raise SystemExit("OUT must differ from PROTO")

ICON_RULE = re.compile(r'^\[data-i="[^{]*\{--i:url\(')

# ---------------------------------------------------------------- copy the prototype
out.mkdir(parents=True, exist_ok=True)
for f in proto.iterdir():
    if f.is_dir():
        shutil.copytree(f, out / f.name, dirs_exist_ok=True)
    else:
        shutil.copy2(f, out / f.name)

# ---------------------------------------------------------------- shared styles and icons
main = (proto / "Main.dc.html").read_text()
style = main.split("<style>", 1)[1].split("</style>", 1)[0].strip("\n")
base = [ln for ln in style.split("\n") if not ICON_RULE.match(ln)]

icons, seen = [], set()
for f in sorted(proto.glob("*.dc.html")):
    if f.name == "App.dc.html":
        continue
    for ln in f.read_text().split("\n"):
        if ICON_RULE.match(ln) and ln not in seen:
            seen.add(ln)
            icons.append(ln)


def icon_rule(name):
    needle = f'[data-i="{name}" i]'
    for ln in icons:
        if ln.startswith(needle):
            return ln
    raise SystemExit(f"icon not found: {name}")


SVG_OPEN = ("%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='black' "
            "stroke-width='1.75' stroke-linecap='round' stroke-linejoin='round'%3E")
spec = json.loads((src / "icons.json").read_text())
added = []
for name, inner in spec["new"].items():
    if f'[data-i="{name}" i]' in "\n".join(icons):
        raise SystemExit(f"icon already exists: {name}")
    enc = inner.replace("<", "%3C").replace(">", "%3E")
    added.append(f'[data-i="{name}" i]{{--i:url("data:image/svg+xml,{SVG_OPEN}{enc}%3C/svg%3E")}}')
icons.extend(added)
css = spec["css"]

# Every icon name the new markup uses, so each patched file can carry the rules it needs.
# Names set from data in setup.js ({{ ... }} in the markup) are listed by hand.
DYNAMIC = ["check", "chevron-right", "minus", "accounts payable", "customer support", "procurement", "table-2", "mail",
           "inbox", "postgresql database", "circle-check", "question", "clock"]


def used_icons(text):
    names = set(re.findall(r'data-i="([^"{]+)"', text))
    if "SetupC" in text:
        names.update(DYNAMIC)
    return sorted(n for n in names if n)


# ---------------------------------------------------------------- fragments
iv = (src / "interview.frag.html").read_text().strip("\n")
setup_js = (src / "setup.js").read_text().strip("\n")
frags = {
    "<!--frag:interview:company-->": iv.replace("IV.", "setup.company."),
    "<!--frag:interview:unit-->": iv.replace("IV.", "setup.unit."),
}


def expand(text):
    for k, v in frags.items():
        text = text.replace(k, v)
    left = re.findall(r"<!--frag:[^>]*-->", text)
    if left:
        raise SystemExit(f"unknown fragment {left}")
    return text


setup_body = expand((src / "setup.body.html").read_text().strip("\n"))
checklist_body = expand((src / "checklist.body.html").read_text().strip("\n"))
frags["<!--frag:setup-body-->"] = setup_body
frags["<!--frag:checklist-body-->"] = checklist_body
for name in ("IV.",):
    for body in (setup_body, checklist_body):
        if name in body:
            raise SystemExit(f"unexpanded {name} in a body")


def with_rules(text, extra):
    """Add the icon and CSS rules the text needs and does not have yet, before its first </style>."""
    have = text.split("</style>", 1)[0]
    rules = []
    for n in used_icons(extra):
        needle = f'[data-i="{n}" i]'
        if needle not in have:
            rules.append(icon_rule(n))
    rules += [r for r in css if r not in have]
    return text.replace("</style>", "\n".join(rules) + "\n</style>", 1) if rules else text


HEAD = """<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>{title}</title>
<script src="./support.js"></script>
<link rel="stylesheet" href="ds/bespokeagenticsdesignsystem_167e29/styles.css">
<link rel="stylesheet" href="ds/bespokeagenticsdesignsystem_167e29/tokens/fonts.css">
<link rel="stylesheet" href="ds/bespokeagenticsdesignsystem_167e29/tokens/colors.css">
<link rel="stylesheet" href="ds/bespokeagenticsdesignsystem_167e29/tokens/typography.css">
<link rel="stylesheet" href="ds/bespokeagenticsdesignsystem_167e29/tokens/spacing.css">
<link rel="stylesheet" href="ds/bespokeagenticsdesignsystem_167e29/tokens/effects.css">
<script src="ds/bespokeagenticsdesignsystem_167e29/_ds_bundle.js"></script>
</head>
<body>
<x-dc>
<helmet>
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=DM+Sans:wght@300;400;500;600;700;800&family=DM+Mono:wght@400;500&display=swap">
<style>
"""
ROOT = ('<div data-theme="{{ theme }}" style="display: flex; flex-wrap: wrap; align-content: flex-start; '
        'min-height: 1000px; background: var(--surface-page); color: var(--text-primary); '
        'font-family: var(--font-body); font-size: 14px; line-height: 1.5">')
RAIL = ('<div data-m="rail" style="flex: 1 1 100%; max-width: 100%; box-sizing: border-box; position: sticky; top: 0; '
        'z-index: 5; background: var(--surface-default); border-bottom: 1px solid var(--border-default)">\n'
        '<dc-import name="Sidebar" theme="{{ theme }}" active="admin" hint-size="1440px,64px"></dc-import>\n</div>')

# ---------------------------------------------------------------- new artboards
boards = json.loads((src / "boards.json").read_text())
host = (src / "standalone.js").read_text().strip("\n").replace("/*frag:setup-js*/", setup_js)
for name, meta in boards.items():
    inner = setup_body if meta["body"] == "setup" else RAIL + "\n" + checklist_body
    body = ROOT + "\n" + inner + "\n</div>"
    props = json.dumps({"dark": {"editor": "boolean", "default": False}, "$preview": {"width": 1440, "height": meta["height"]}},
                       separators=(",", ":"))
    js = f"const SU_START = '{meta['start']}';\n" + host
    text = "".join([
        HEAD.format(title=meta["title"]), "\n".join(base), "\n", "\n".join(icons), "\n", "\n".join(css), "\n",
        "</style>\n</helmet>\n", body, "\n</x-dc>\n",
        f"<script type=\"text/x-dc\" data-dc-script data-props='{props}'>\n", js, "\n</script>\n</body>\n</html>\n",
    ])
    (out / f"{name}.dc.html").write_text(text)
    print(f"built    {name}.dc.html  {len(text):,} bytes")

# ---------------------------------------------------------------- edits to existing files
blocks = re.split(r"^=== ", (src / "patches.txt").read_text(), flags=re.M)[1:]
edits = {}
for b in blocks:
    head, rest = b.split("\n", 1)
    fname, why = head.split(": ", 1)
    find = rest.split("--- find\n", 1)[1].split("\n--- replace\n", 1)[0]
    repl = rest.split("\n--- replace\n", 1)[1]
    repl = repl[:-1] if repl.endswith("\n") else repl
    edits.setdefault(fname, []).append((why, find, repl))

for fname, items in edits.items():
    path = out / f"{fname}.dc.html"
    text = path.read_text()
    extra = ""
    for why, find, repl in items:
        n = text.count(find)
        if n != 1:
            raise SystemExit(f"{fname}: edit '{why}' matched {n} times, expected 1")
        repl = repl.replace("/*frag:setup-js*/", setup_js)
        repl = expand(repl)
        extra += repl
        text = text.replace(find, repl)
    text = with_rules(text, extra)
    path.write_text(text)
    print(f"edited   {fname}.dc.html  {len(items)} edit(s)")

# ---------------------------------------------------------------- canvas
c = json.loads((proto / "canvas.json").read_text())
row_y = max(b["y"] + b["h"] for b in c["boards"].values() if b.get("page") == "screens") + 160
for i, (name, meta) in enumerate(boards.items()):
    key = f"{name}.dc.html"
    if key in c["boards"]:
        raise SystemExit(f"{key} is already on the canvas")
    c["boards"][key] = {"x": i * 1520, "y": row_y, "w": 1440, "h": meta["height"], "title": meta["canvas"],
                        "expand": "fill", "page": "screens", "is_interactive": True}
    c["order"].insert(c["order"].index("Sidebar.dc.html"), key)
# Admin gained the setup checklist line, so its board grows to the measured page height.
c["boards"]["Admin.dc.html"]["h"] = 1630
c["notes"]["onboarding"] = {
    "x": 3 * 1520, "y": row_y, "w": 520, "page": "screens", "fill": "green",
    "text": "Added on 2026-11-28: setup and onboarding\n\n"
            "Screens 18, 19 and 20 are new. 18 starts at the setup code, 19 at the company interview, and 20 is the "
            "checklist an org admin sees when setup is done. Admin links to 20.\n\n"
            "18: press Play, use the sample code, and follow the Continue buttons. Every test runs by itself, and "
            "the sign-in test has a failed example. 19: pick one of the answers or type your own, change or leave out a "
            "fact, attach the sample document, then hand the unit interview to Maya Chen and see the unit home during setup. 20: reopen the company interview, remind a lead, "
            "add a second org admin, blank out a passage of an answer, or remove the sample unit.\n\n"
            "The unified app now opens on setup.\n\nAll names, answers and numbers are sample data.",
}
how = c["notes"]["apphowto"]["text"]
old = "How to use the unified app\n\nPress Play."
if how.count(old) != 1:
    raise SystemExit("apphowto note changed; update the build")
c["notes"]["apphowto"]["text"] = how.replace(old, old + " Setup comes first: the setup code, keys and sign-in, the interviews, "
                                             "limits and a first system. \"Skip setup in this prototype\" at the top goes straight "
                                             "to the app, and Admin links back to the setup checklist.", 1)
(out / "canvas.json").write_text(json.dumps(c, indent=1))
print("canvas   boards:", len(c["boards"]))
