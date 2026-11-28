"""Assemble the proposal artboards (.dc.html) and patch the copied existing ones.

Each new artboard is written as small files in SRC:
  <Name>.body.html   the markup that goes inside <x-dc>, after <helmet>
  <Name>.js          the logic: `class Component extends DCLogic { ... }`
and one entry in SRC/boards.json: {"<Name>": {"title": "...", "props": {...}}}

The shared page styles and the icon set are taken from the existing prototype, so the
new artboards use exactly the same base rules and icons as the screens they extend.
SRC/icons.json adds a few icons (as SVG paths) and names that reuse an existing icon.

The existing screens are copied unchanged, except for the small, listed edits in
SRC/patches.json (entry points to the new screens). Each edit must match exactly once,
or the build stops. That makes the build safe to run again after the live prototype changes.

Usage, from the repository root:
  python3 docs/proposals/five-ideas/tools/build_boards.py docs/prototype \
      docs/proposals/five-ideas/src docs/proposals/five-ideas/prototype
"""
import json
import pathlib
import re
import sys

proto, src, out = (pathlib.Path(p) for p in sys.argv[1:4])

ICON_RULE = re.compile(r'^\[data-i="[^{]*\{--i:url\(')
# Desk is not listed: the proposal replaces it.
EXISTING = [
    "Main", "Describe", "Editor", "Rehearsal", "Receipt", "Admin", "Live", "Process",
    "Connections", "Logs", "Learning", "Library", "Analytics", "Sidebar",
]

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


def url_of(name):
    needle = f'[data-i="{name}" i]'
    for ln in icons:
        if needle in ln:
            return ln[ln.index("{--i:") + 5 : ln.rindex("}")]
    raise SystemExit(f"icon not found: {name}")


SVG_OPEN = ("%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='black' "
            "stroke-width='1.75' stroke-linecap='round' stroke-linejoin='round'%3E")
spec = json.loads((src / "icons.json").read_text())
added = []
for name, inner in spec["new"].items():
    enc = inner.replace("<", "%3C").replace(">", "%3E")
    rule = f'[data-i="{name}" i]{{--i:url("data:image/svg+xml,{SVG_OPEN}{enc}%3C/svg%3E")}}'
    icons.append(rule)
    added.append(rule)
for name, target in spec["alias"].items():
    rule = f'[data-i="{name}" i]{{--i:{url_of(target)}}}'
    icons.append(rule)
    added.append(rule)

# The design system draws badge and stat labels at 11px. The spec asks for 11.5px at least.
FIX = '[style*="font-size: 11px"]{font-size:11.5px !important}'
icons.append(FIX)
added.append(FIX)

# ---------------------------------------------------------------- shared fragment: the playbook's three pages
TAB = ('<a href="{href}"{cur} style="display: flex; align-items: center; min-height: 40px; padding: 4px 16px; '
       'font-size: 14px; font-weight: 600; text-decoration: none; color: {fg}; background: {bg}; border-radius: 6px">'
       '<i data-i="{ic}" aria-hidden="true"></i>{label}</a>')
TABS = [("rules", "Editor.dc.html", "rule", "Rules"), ("handover", "Handover.dc.html", "handover", "Handover"),
        ("autonomy", "Autonomy.dc.html", "level", "How far it acts alone")]


def pbtabs(active):
    rows = []
    for key, href, ic, label in TABS:
        on = key == active
        rows.append(TAB.format(href=href, ic=ic, label=label, cur=' aria-current="page"' if on else "",
                               fg="var(--text-heading)" if on else "var(--text-wordmark)",
                               bg="var(--surface-default)" if on else "transparent"))
    return ('<nav aria-label="Pages of this playbook" style="display: flex; flex-wrap: wrap; align-self: flex-start; '
            'gap: 4px; padding: 4px; border-radius: 10px; background: var(--surface-raised)">\n'
            + "\n".join(rows) + "\n</nav>")


fragments = {f"pbtabs-{k}": pbtabs(k) for k, *_ in TABS}


def expand(text):
    for name, frag in fragments.items():
        text = text.replace(f"<!--frag:{name}-->", frag)
    left = re.findall(r"<!--frag:[^>]*-->", text)
    if left:
        raise SystemExit(f"unknown fragment {left}")
    return text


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

# ---------------------------------------------------------------- new artboards
boards = json.loads((src / "boards.json").read_text())
for name, meta in boards.items():
    body = expand((src / f"{name}.body.html").read_text().strip("\n"))
    js = (src / f"{name}.js").read_text().strip("\n")
    props = json.dumps(meta["props"], separators=(",", ":"))
    if "'" in props:
        raise SystemExit(f"{name}: data-props must not contain a single quote")
    text = "".join([
        HEAD.format(title=meta["title"]), "\n".join(base), "\n", "\n".join(icons), "\n",
        "</style>\n</helmet>\n", body, "\n</x-dc>\n",
        f"<script type=\"text/x-dc\" data-dc-script data-props='{props}'>\n", js, "\n</script>\n</body>\n</html>\n",
    ])
    (out / f"{name}.dc.html").write_text(text)
    print(f"built    {name}.dc.html  {len(text):,} bytes")

# ---------------------------------------------------------------- existing screens
PATCHES = json.loads((src / "patches.json").read_text())
for name in EXISTING:
    text = (proto / f"{name}.dc.html").read_text()
    edits = PATCHES.get(name, [])
    for e in edits:
        find, repl = expand(e["find"]), expand(e["replace"])
        n = text.count(find)
        if n != 1:
            raise SystemExit(f"{name}: edit '{e['why']}' matched {n} times, expected 1")
        text = text.replace(find, repl)
    if name != "Sidebar":
        missing = [r for r in added if r not in text]
        text = text.replace("</style>", "\n".join(missing) + "\n</style>", 1)
    (out / f"{name}.dc.html").write_text(text)
    print(f"copied   {name}.dc.html  {len(edits)} edit(s)")
