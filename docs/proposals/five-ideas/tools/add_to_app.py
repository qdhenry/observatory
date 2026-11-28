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

It also writes Main.dc.html (screen 1), Editor.dc.html (screen 3) and canvas.json beside OUT_APP_FILE: Unit home
lists the same decisions as the Desk, the playbook is Live on all three of its pages, and the review notes say
what the app holds.

Usage, from the repository root:
  python3 docs/proposals/five-ideas/tools/add_to_app.py PROTO docs/proposals/five-ideas/src OUT_APP_FILE
"""
import json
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

# ---------------------------------------------------------------- Unit home lists the redesigned Desk's decisions
# The same edits go to the app and to the Unit home artboard (screen 1), which share this code.
HOME = [
    ("the four decisions of the redesigned Desk",
     "{ tone: 'warning', kind: 'Approval', ago: '12 min ago', title: 'Approve $18,400 payment to Halcyon Freight?', sub: 'New vendor, and over the $10,000 limit' },\n"
     "{ tone: 'brand', kind: 'Question', ago: '1 hour ago', title: 'Brightline Supply invoice is 3.1% over its PO. Pay it?', sub: 'No rule covers 2 to 5% yet' },\n"
     "{ tone: 'neutral', kind: 'Shadow', ago: '2 hours ago', title: 'Vendor onboarding disagreed with Sam on Orchard Catering', sub: 'Observatory would have asked for a W-9 first' },\n"
     "{ tone: 'error', kind: 'No rule', ago: 'Yesterday', title: 'Credit note from Meridian Labs matched no rule', sub: 'Tell Observatory what should happen' }],",
     "{ tone: 'brand', kind: 'Question', ago: 'oldest 1 hour ago', title: '9 invoices are 2 to 5% over the PO, with freight added', sub: 'One answer covers them' },\n"
     "{ tone: 'warning', kind: 'Approval', ago: '12 min ago', title: 'Approve $18,400 payment to Halcyon Freight?', sub: 'New vendor, and over the $10,000 limit' },\n"
     "{ tone: 'error', kind: 'No rule', ago: 'Yesterday', title: 'Credit note from Meridian Labs matched no rule', sub: 'Tell Observatory what should happen' },\n"
     "{ tone: 'neutral', kind: 'Spot check', ago: 'This week', title: 'Check 3 that Observatory handled alone', sub: 'Picked at random from 212 this week' }],"),
    ("a tip for the new kind", "'No rule': 'Nothing in the playbook matched. Say what should happen and it becomes a rule.',",
     "'No rule': 'Nothing in the playbook matched. Say what should happen and it becomes a rule.',\n"
     "'Spot check': 'Finished runs that a person judges without seeing the result first.',"),
    ("in the app, the list follows what the Desk still has open", "const playbooks = u.playbooks.map((p) => p).sort(",
     "const dk = inApp && isAp && this.app.state.desk ? this.app.state.desk : null;\n"
     "const waits = dk ? u.waiting.filter((w, i) => [!dk.group, !dk.ap, !dk.nr, dk.spotAt < 3][i]) : u.waiting;\n"
     "const playbooks = u.playbooks.map((p) => p).sort("),
    ("the count follows the list", "waitTitle: u.waiting.length + ' waiting on you',\nwaiting: u.waiting.map((w, i) => ({",
     "waitTitle: waits.length ? waits.length + ' waiting on you' : 'Nothing is waiting on you',\nwaiting: waits.map((w, i) => ({"),
    ("the number tile follows the list", "stats: u.stats,\n", "stats: u.stats.map((st, i) => (i === 0 && dk ? Object.assign({}, st, { value: String(waits.length) }) : st)),\n"),
]
home = (proto / "Main.dc.html").read_text()
for why, find, repl in HOME:
    for label in ("app", "home"):
        text = app if label == "app" else home
        if text.count(find) != 1:
            raise SystemExit(f"Unit home edit '{why}' matched {text.count(find)} times in the {label}, expected 1")
        if label == "app":
            app = text.replace(find, repl)
        else:
            home = text.replace(find, repl)
(out.parent / "Main.dc.html").write_text(home)

# ---------------------------------------------------------------- the playbook is Live on all three of its pages
# Handover and "How far it acts alone" show Vendor invoices as Live, and so does Unit home. The Rules page
# showed it as Draft. Q decided on 2026-11-28 that all three say Live. The same edit goes to the app and to
# the Rules artboard (screen 3).
BADGE = ('tone="neutral"><i data-i="draft" aria-hidden="true" data-s="14"></i>Draft</x-import>\n</div>\n'
         '<nav aria-label="Pages of this playbook"')
BADGE_LIVE = ('tone="success"><i data-i="live" aria-hidden="true" data-s="14"></i>Live</x-import>\n</div>\n'
              '<nav aria-label="Pages of this playbook"')
NOW = "background: var(--interactive-active); border: 1px solid var(--accent-strong); color: var(--text-heading)"
NOT_NOW = "border: 1px solid var(--border-default); color: var(--text-wordmark)"
LI = '<li style="padding: 6px 12px; border-radius: 9999px; {style}"><i data-i="{ic}" aria-hidden="true" data-s="14"></i>{label}</li>'


def playbook_live(text, where):
    if text.count(BADGE) != 1:
        raise SystemExit(f"{where}: the Draft badge matched {text.count(BADGE)} times, expected 1")
    text = text.replace(BADGE, BADGE_LIVE)
    start = '<ol aria-label="Playbook status"'
    if text.count(start) != 1:
        raise SystemExit(f"{where}: the stage list matched {text.count(start)} times, expected 1")
    a = text.index(start)
    b = text.index("</ol>", a)
    stages = text[a:b]
    for old, new in ((LI.format(style=NOW, ic="draft", label="Draft"), LI.format(style=NOT_NOW, ic="draft", label="Draft")),
                     (LI.format(style=NOT_NOW, ic="live", label="Live"), LI.format(style=NOW, ic="live", label="Live"))):
        if stages.count(old) != 1:
            raise SystemExit(f"{where}: a stage of the list did not match exactly once")
        stages = stages.replace(old, new)
    # The three connectors between the four stages are finished paths now.
    if stages.count('data-flow="idle"') != 3:
        raise SystemExit(f"{where}: expected 3 connectors in the stage list")
    stages = stages.replace('data-flow="idle"', 'data-flow="done"')
    return text[:a] + stages + text[b:]


app = playbook_live(app, "app")
(out.parent / "Editor.dc.html").write_text(playbook_live((proto / "Editor.dc.html").read_text(), "Editor"))

# ---------------------------------------------------------------- the canvas notes say what the app now holds
canvas = json.loads((proto / "canvas.json").read_text())
NOTES = [
    ("additions", "The unified app on the first page does not include these screens yet.",
     "Since 2026-11-28 the unified app includes screens 15, 16, 17, 3b and 3c, and its Desk is the redesigned screen 5."),
    ("apphowto", "Admin links back to the setup checklist.",
     "Admin links back to the setup checklist. Add a process now starts from what your team already does. Playbooks has three pages: "
     "Rules, Handover and How far it acts alone. The Organization menu has Work map and Business language."),
    ("apphowto", "2. Desk: open an item to see the case, the rule that fired and the evidence side by side.",
     "2. Desk: this is no longer a slide-out. Pick a decision on the left and answer it on the right: pay a group with one answer, "
     "stop a payment, do the spot checks."),
    ("apphowto", "Five flows open as slide-outs from the right:", "Four flows open as slide-outs from the right (the Desk works on the page):"),
]
for note, find, repl in NOTES:
    text = canvas["notes"][note]["text"]
    if text.count(find) != 1:
        raise SystemExit(f"canvas note '{note}': {find[:40]!r} matched {text.count(find)} times")
    canvas["notes"][note]["text"] = text.replace(find, repl)
(out.parent / "canvas.json").write_text(json.dumps(canvas, indent=1))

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
