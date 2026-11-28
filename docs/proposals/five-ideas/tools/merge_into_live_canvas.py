"""Add the five accepted ideas' screens to a copy of the live prototype's index.

Usage: merge_into_live_canvas.py LIVE_CANVAS_JSON OUT_JSON
Only adds: five artboards on the Screens page, new titles for three changed screens, and one note.
"""
import json
import sys

src, out = sys.argv[1], sys.argv[2]
c = json.loads(open(src).read())
row_y = 5900
new = [
    ("Xray.dc.html", "15 · What your team already does", 2040),
    ("Language.dc.html", "16 · Business language", 1640),
    ("WorkMap.dc.html", "17 · Work map", 1540),
    ("Handover.dc.html", "3b · Playbook: Handover", 1100),
    ("Autonomy.dc.html", "3c · Playbook: How far it acts alone", 1190),
]
for i, (name, title, h) in enumerate(new):
    if name in c["boards"]:
        raise SystemExit(f"{name} is already on the canvas")
    c["boards"][name] = {"x": i * 1520, "y": row_y, "w": 1440, "h": h, "title": title, "expand": "fill",
                         "page": "screens", "is_interactive": True}
    c["order"].insert(c["order"].index("Sidebar.dc.html"), name)
c["boards"]["Desk.dc.html"].update({"h": 1060, "title": "5 · Desk (by decision)"})
c["boards"]["Editor.dc.html"]["h"] = 1450
c["notes"]["additions"] = {
    "x": 7600, "y": row_y, "w": 520, "page": "screens", "fill": "green",
    "text": "Added on 2026-11-27: the five accepted ideas\n\nScreens 15, 16, 17, 3b and 3c are new, and screen 5 (Desk) is redesigned. "
            "On screen 1, Add a process now opens screen 15. Screen 3 has three pages under its title. "
            "The Organization menu has two new pages: Work map and Business language.\n\n"
            "The unified app on the first page does not include these screens yet.\n\n"
            "15: pick a path and answer the four questions. 5: pay a group with one answer, stop a payment, do the spot checks. "
            "3c: press Play 8 weeks.\n\nAll names, vendors and numbers are sample data.",
}
open(out, "w").write(json.dumps(c, indent=1))
print("boards:", len(c["boards"]))
