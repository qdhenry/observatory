"""Add the five ideas' screens (15, 16, 17, 3b, 3c) to the unified app, and replace its Desk with the redesigned screen 5.

Each screen is written once, in docs/proposals/five-ideas/src, as an artboard: a <main> with
bare {{ holes }}, links to other artboards, and a `class Component extends DCLogic`.
This tool converts each one for the app, where screens share one page:
  - the class becomes `class <Name>C extends Sub`, so its state lives under the app's state;
  - every hole gains the screen's prefix ({{ sel.name }} -> {{ workmap.sel.name }}), except
    loop variables and the app's own values (theme, n16, go);
  - a link to another artboard becomes a button that changes the app's screen.
It then adds the screens to the app's navigation, search and playbook tabs.
The redesigned Desk works each decision on the page, so the app's Desk slide-out (F2) is removed with the old Desk.

Run it on a prototype folder that already has setup in the app (build_onboarding.py runs first).
It stops if the app already has these screens, or if an edit does not match exactly once.

Usage, from the repository root:
  python3 docs/proposals/five-ideas/tools/add_to_app.py PROTO docs/proposals/five-ideas/src OUT_APP_FILE
"""
import pathlib
import re
import sys

proto, src, out = (pathlib.Path(p) for p in sys.argv[1:4])
app = (proto / "App.dc.html").read_text()
if "class XrayC" in app or "DK_HOLDS" in app:
    raise SystemExit("the app already has these screens")

SCREENS = [("Xray", "xray"), ("Language", "language"), ("WorkMap", "workmap"), ("Handover", "handover"), ("Autonomy", "autonomy")]
FILE_SCREEN = {"Describe.dc.html": "describe", "Editor.dc.html": "editor", "WorkMap.dc.html": "workmap", "Xray.dc.html": "xray",
               "Handover.dc.html": "handover", "Autonomy.dc.html": "autonomy", "Live.dc.html": "live", "Language.dc.html": "language",
               "Main.dc.html": "home", "Desk.dc.html": "desk", "Receipt.dc.html": "receipt"}
APP_VALUES = {"theme", "n16", "n18", "go", "true", "false", "null"}

# ---------------------------------------------------------------- the playbook's three pages, as buttons
TAB = ('<button onClick="{{{{ go.{to} }}}}"{cur} style="display: flex; align-items: center; min-height: 40px; padding: 4px 16px; '
       'font: inherit; font-size: 14px; font-weight: 600; color: {fg}; background: {bg}; border: 0; border-radius: 6px; cursor: pointer">'
       '<i data-i="{ic}" aria-hidden="true"></i>{label}</button>')
TABS = [("rules", "editor", "rule", "Rules"), ("handover", "handover", "handover", "Handover"),
        ("autonomy", "autonomy", "level", "How far it acts alone")]


def pbtabs(active):
    rows = []
    for key, to, ic, label in TABS:
        on = key == active
        rows.append(TAB.format(to=to, ic=ic, label=label, cur=' aria-current="page"' if on else "",
                               fg="var(--text-heading)" if on else "var(--text-wordmark)",
                               bg="var(--surface-default)" if on else "transparent"))
    return ('<nav aria-label="Pages of this playbook" style="display: flex; flex-wrap: wrap; align-self: flex-start; '
            'gap: 4px; padding: 4px; border-radius: 10px; background: var(--surface-raised)">\n' + "\n".join(rows) + "\n</nav>")


# ---------------------------------------------------------------- markup: links, then holes
RESET = "font: inherit; padding: 0; color: var(--accent); background: none; border: 0; cursor: pointer; text-align: left; "
LINK = re.compile(r'<a href="([^"]+)"([^>]*?) style="([^"]*)">(.*?)</a>', re.S)


def links(text):
    def one(m):
        href, attrs, style, inner = m.groups()
        hole = re.fullmatch(r"\{\{\s*([\w.$]+)\.href\s*\}\}", href)
        if hole:
            handler = "{{ " + hole.group(1) + ".go }}"
        elif href in FILE_SCREEN:
            handler = "{{ go." + FILE_SCREEN[href] + " }}"
        else:
            raise SystemExit(f"link to an unknown place: {href}")
        return f'<button onClick="{handler}"{attrs} style="{RESET}{style}">{inner}</button>'
    text, n = LINK.subn(one, text)
    if "<a " in text:
        raise SystemExit("a link was not converted")
    return text


TOKEN = re.compile(r"(<sc-for\b[^>]*>)|(</sc-for>)|(\{\{\s*[^}]+?\s*\}\})")
HOLE = re.compile(r"\{\{\s*([^}]+?)\s*\}\}")


def prefix(text, key):
    scope = []

    def hole(m):
        path = m.group(1)
        root = path.split(".")[0]
        if root in scope or root in APP_VALUES or root.startswith("$") or root[0].isdigit():
            return "{{ " + path + " }}"
        return "{{ " + key + "." + path + " }}"

    def tok(m):
        if m.group(1):
            tag = HOLE.sub(hole, m.group(1))
            scope.append(re.search(r'\bas="([^"]+)"', m.group(1)).group(1))
            return tag
        if m.group(2):
            scope.pop()
            return m.group(2)
        return HOLE.sub(hole, m.group(3))

    text = TOKEN.sub(tok, text)
    if scope:
        raise SystemExit("unbalanced sc-for")
    return text


def convert(name, key, js_edits=()):
    """One artboard source -> (the app's <sc-if> block, the app's class)."""
    body = (src / f"{name}.body.html").read_text()
    for k, *_ in TABS:
        body = body.replace(f"<!--frag:pbtabs-{k}-->", pbtabs(k))
    if "<!--frag:" in body:
        raise SystemExit(f"{name}: unknown fragment")
    main = body[body.index("<main "): body.rindex("</main>") + len("</main>")]
    main = prefix(links(main), key)
    block = f'<sc-if value="{{{{ at.{key} }}}}" hint-placeholder-val="{{{{ false }}}}">\n{main}\n</sc-if>'
    js = (src / f"{name}.js").read_text().strip("\n")
    for old, new in (("class Component extends DCLogic {", f"class {name}C extends Sub {{"),
                     ("constructor(props) {\nsuper(props);", "constructor(app, key) {\nsuper(app, key);"),
                     ("\nrenderVals() {", "\nrenderVals() { return obsLinks(this.app, this.vals()); }\nvals() {")) + tuple(js_edits):
        if js.count(old) != 1:
            raise SystemExit(f"{name}.js: {old!r} matched {js.count(old)} times")
        js = js.replace(old, new)
    return block, js


blocks, classes = [], []
for name, key in SCREENS:
    b, j = convert(name, key)
    blocks.append(b)
    classes.append(j)

# ---------------------------------------------------------------- the redesigned Desk replaces the app's Desk
# The navigation shows how many decisions are open, so the Desk reports that number.
desk_block, desk_js = convert("Desk", "desk", [("return {\ntheme: this.props.dark ? 'dark' : 'light', n16: 16,\nheadline:",
                                                "return {\nopenCount: decisions,\ntheme: this.props.dark ? 'dark' : 'light', n16: 16,\nheadline:")])


def cut(text, start, end, repl, why):
    if text.count(start) != 1 or text.count(end) != 1:
        raise SystemExit(f"'{why}': a boundary does not match exactly once")
    a, b = text.index(start), text.index(end)
    if a >= b:
        raise SystemExit(f"'{why}': boundaries are out of order")
    return text[:a] + repl + text[b:]


app = cut(app, '<sc-if value="{{ at.desk }}" hint-placeholder-val="{{ false }}">', '<sc-if value="{{ at.receipt }}" hint-placeholder-val="{{ false }}">',
          desk_block + "\n", "the Desk screen")
app = cut(app, '<sc-if value="{{ panel.isDesk }}" hint-placeholder-val="{{ false }}">', '<sc-if value="{{ panel.isRun }}" hint-placeholder-val="{{ false }}">',
          "", "the Desk slide-out")
app = cut(app, "class DeskC extends Sub {", "class AdminC extends Sub {", desk_js + "\n", "the Desk logic")

HELPER = ("/* The five ideas' screens (15, 16, 17, 3b, 3c), converted from docs/proposals/five-ideas/src by add_to_app.py. */\n"
          "const OBS_FILE_SCREEN = " + repr(FILE_SCREEN).replace("'", "'") + ";\n"
          "const obsLinks = (app, v) => {\n"
          "const walk = (x) => {\n"
          "if (Array.isArray(x)) { x.forEach(walk); return; }\n"
          "if (!x || typeof x !== 'object') return;\n"
          "if (typeof x.href === 'string' && OBS_FILE_SCREEN[x.href]) { const to = OBS_FILE_SCREEN[x.href]; x.go = () => { app.setState({ screen: to, stack: [], menu: null }); try { window.scrollTo(0, 0); } catch (e) {} }; }\n"
          "Object.keys(x).forEach((k) => { if (x[k] && typeof x[k] === 'object') walk(x[k]); });\n"
          "};\nwalk(v);\nreturn v;\n};\n")

# ---------------------------------------------------------------- edits to the app
EDITS = [
    ("the five screens", '<sc-if value="{{ at.other }}" hint-placeholder-val="{{ false }}">',
     "\n".join(blocks) + '\n<sc-if value="{{ at.other }}" hint-placeholder-val="{{ false }}">'),
    ("their logic", "const OBS_ORG = [", HELPER + "\n".join(classes) + "\nconst OBS_ORG = ["),
    ("host them", "setup: new SetupC(this, 'setup', { inApp: true }),",
     "setup: new SetupC(this, 'setup', { inApp: true }), " + ", ".join(f"{k}: new {n}C(this, '{k}')" for n, k in SCREENS) + ","),
    ("screens", "'analytics', 'setup', 'checklist'];", "'analytics', 'setup', 'checklist', " + ", ".join(f"'{k}'" for _, k in SCREENS) + "];"),
    ("sections", "setup: 'home', checklist: 'admin' }[s.screen];",
     "setup: 'home', checklist: 'admin', xray: 'playbooks', handover: 'playbooks', autonomy: 'playbooks', workmap: 'workmap', language: 'language' }[s.screen];"),
    ("pages that belong to one unit", "const scoped = { describe: 'Playbooks', editor: 'Playbooks',",
     "const scoped = { xray: 'Playbooks', handover: 'Playbooks', autonomy: 'Playbooks', describe: 'Playbooks', editor: 'Playbooks',"),
    ("unit switch", "['describe', 'editor', 'rehearsal', 'desk', 'receipt', 'learning'].indexOf(s.screen) >= 0) n.screen = 'home';",
     "['xray', 'handover', 'autonomy', 'describe', 'editor', 'rehearsal', 'desk', 'receipt', 'learning'].indexOf(s.screen) >= 0) n.screen = 'home';"),
    ("Organization menu: Work map", "{ key: 'live', ic: 'radio', go: 'live', href: 'Live.dc.html', name: 'All activity', sub: 'Every unit, as it happens', live: true },",
     "{ key: 'live', ic: 'radio', go: 'live', href: 'Live.dc.html', name: 'All activity', sub: 'Every unit, as it happens', live: true },\n"
     "{ key: 'workmap', ic: 'work map', go: 'workmap', href: 'WorkMap.dc.html', name: 'Work map', sub: 'Every kind of work, and who does it now' },"),
    ("Organization menu: Business language", "{ key: 'connections', ic: 'cable', go: 'connections', href: 'Connections.dc.html', name: 'Data connections', sub: 'The systems Observatory can reach' },",
     "{ key: 'connections', ic: 'cable', go: 'connections', href: 'Connections.dc.html', name: 'Data connections', sub: 'The systems Observatory can reach' },\n"
     "{ key: 'language', ic: 'business language', go: 'language', href: 'Language.dc.html', name: 'Business language', sub: 'One meaning for vendor, invoice and order' },"),
    ("search", "['act', 'plus', 'Add a process', 'Describe it in your own words', 'describe', 'new create playbook describe process', 9],",
     "['act', 'plus', 'Add a process', 'Start from what your team already does', 'xray', 'new create playbook describe process watch found', 9],\n"
     "['page', 'work map', 'Work map', 'Every kind of work, and who does it now', 'workmap', 'map progress coverage convert next automation hours', 0],\n"
     "['page', 'business language', 'Business language', 'One meaning for vendor, invoice and order', 'language', 'objects vocabulary records match same vendor source of truth fields', 0],\n"
     "['page', 'handover', 'Handover of Vendor invoices', 'Who does each stage now', 'handover', 'handover takeover existing workflow procedure import shadow', 0],\n"
     "['page', 'level', 'How far Vendor invoices acts alone', 'Each kind of decision and its level', 'autonomy', 'autonomy level ladder evidence spot check ceiling', 0],"),
    ("search files", "analytics: 'Analytics', checklist: 'Checklist' };",
     "analytics: 'Analytics', checklist: 'Checklist', workmap: 'WorkMap', language: 'Language', xray: 'Xray', handover: 'Handover', autonomy: 'Autonomy' };"),
    ("Add a process starts from what the team already does",
     '<button onClick="{{ go.describe }}" style="font: inherit; padding: 0; background: none; border: 0; color: var(--accent); cursor: pointer; text-align: left; display: inline-flex; align-items: center; min-height: 44px; padding: 0 20px;',
     '<button onClick="{{ go.xray }}" style="font: inherit; padding: 0; background: none; border: 0; color: var(--accent); cursor: pointer; text-align: left; display: inline-flex; align-items: center; min-height: 44px; padding: 0 20px;'),
    ("the playbook's three pages under its title",
     'Draft</x-import>\n</div>\n</div>\n<div style="display: flex; flex-wrap: wrap; align-items: center; gap: 16px">\n<ol aria-label="Playbook status"',
     'Draft</x-import>\n</div>\n' + pbtabs("rules") + '\n</div>\n<div style="display: flex; flex-wrap: wrap; align-items: center; gap: 16px">\n<ol aria-label="Playbook status"'),
    ("no title for a Desk slide-out", "desk: { eyebrow: 'Desk · ' + v.desk.sel.src, title: v.desk.sel.title, width: '1040px', name: 'the desk item' },\n", ""),
    ("search opens the Desk at the matching decision",
     "if (it.p.indexOf('desk:') === 0) { n.desk = Object.assign({}, s.desk, { picked: it.p.slice(5) }); n.stack = [{ kind: 'desk' }]; }",
     "if (it.p.indexOf('desk:') === 0) { const at = { halcyon: 'approval', meridian: 'norule', group: 'group' }[it.p.slice(5)]; if (at) n.desk = Object.assign({}, s.desk, { sel: at }); }"),
    ("search lists the Desk as it is now",
     "['need', 'question', 'Brightline Supply invoice is 3.1% over its PO. Pay it?', 'Desk · for Maya · 1 hour ago', 'desk', 'question tolerance waiting purchase order', 2, 'desk:brightline'],",
     "['need', 'question', '9 invoices are 2 to 5% over the PO, with freight added', 'Desk · for Maya · oldest 1 hour ago', 'desk', 'question tolerance waiting purchase order brightline freight group', 2, 'desk:group'],"),
    ("the setup checklist starts the first process by watching", "startFirst: () => this.host({ screen: 'describe' }),", "startFirst: () => this.host({ screen: 'xray' }),"),
    ("its button says so", 'cursor: pointer">Start with vendor invoices<i data-i="arrow-right" aria-hidden="true" data-a></i></button>',
     'cursor: pointer"><i data-i="watching" aria-hidden="true"></i>Start by watching what your team does</button>'),
]
for why, find, repl in EDITS:
    n = app.count(find)
    if n != 1:
        raise SystemExit(f"edit '{why}' matched {n} times, expected 1")
    app = app.replace(find, repl)

# ---------------------------------------------------------------- icons and small rules the screens need
ICON = re.compile(r'^\[data-i="[^{]*\{--i:', re.M)
have = app.split("</style>", 1)[0]
need = []
for name in [n for n, _ in SCREENS] + ["Desk"]:
    style = (proto / f"{name}.dc.html").read_text().split("<style>", 1)[1].split("</style>", 1)[0]
    for ln in style.split("\n"):
        if (ICON.match(ln) or ln.startswith('[style*="font-size: 11px"]')) and ln not in have and ln not in need:
            need.append(ln)
app = app.replace("</style>", "\n".join(need) + "\n</style>", 1)
out.write_text(app)
print(f"wrote {out}  {len(app):,} bytes, {len(EDITS)} edits, {len(need)} rules added")
