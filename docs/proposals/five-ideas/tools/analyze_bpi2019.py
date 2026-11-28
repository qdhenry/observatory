"""Streaming analysis of the BPI Challenge 2019 purchase-to-pay event log.

Source: van Dongen, Boudewijn (2019): BPI Challenge 2019. Version 1. 4TU.ResearchData. dataset.
https://doi.org/10.4121/uuid:d06aff4b-79f0-45e6-8ec8-e19730c248f1 (CC BY 4.0)

Usage: analyze_bpi2019.py PATH_TO_XES OUT_JSON

Each case is one purchase order item. The script measures:
  1. the size of the log and who performs the events (people, batch jobs, nobody recorded)
  2. how many distinct paths there are and how much of the work the top paths cover
  3. how often a case leaves the commonest path, and how concentrated those variations are
  4. held-out tests: does watching an early window predict the later months?
"""
import collections
import json
import statistics
import sys
import xml.etree.ElementTree as ET
from datetime import datetime, timezone

path, out_path = sys.argv[1], sys.argv[2]
TRACE_KEYS = {"Item Category", "Vendor", "Company", "Purchasing Document"}
act_ids, act_names = {}, []


def aid(name):
    if name not in act_ids:
        act_ids[name] = len(act_names)
        act_names.append(name)
    return act_ids[name]


def rtype(r):
    if r and r.startswith("batch"):
        return "batch"
    if r and r.startswith("user"):
        return "human"
    return "none"


def parse_ts(s):
    try:
        return datetime.fromisoformat(s).timestamp()
    except (ValueError, TypeError):
        return None


cases, cur, ev = [], None, None
in_trace = in_event = False
with open(path, "rb") as fh:
    for kind, el in ET.iterparse(fh, events=("start", "end")):
        tag = el.tag
        if kind == "start":
            if tag == "trace":
                in_trace, cur = True, {"attrs": {}, "acts": [], "rt": [], "res": [], "ts": [], "val": None}
            elif tag == "event":
                in_event, ev = True, {}
            continue
        if tag == "event":
            name = ev.get("concept:name")
            cur["acts"].append(aid(name))
            cur["rt"].append(rtype(ev.get("org:resource")))
            cur["res"].append(ev.get("org:resource"))
            cur["ts"].append(parse_ts(ev.get("time:timestamp")))
            if name == "Create Purchase Order Item" and cur["val"] is None:
                try:
                    cur["val"] = float(ev.get("Cumulative net worth (EUR)", "nan"))
                except ValueError:
                    pass
            in_event = False
            el.clear()
        elif tag == "trace":
            cases.append(cur)
            in_trace = False
            el.clear()
        elif in_event:
            ev[el.get("key")] = el.get("value")
        elif in_trace and el.get("key") in TRACE_KEYS:
            cur["attrs"][el.get("key")] = el.get("value")

N = len(cases)
E = sum(len(c["acts"]) for c in cases)
R = {"source": "BPI Challenge 2019 (CC BY 4.0), doi:10.4121/uuid:d06aff4b-79f0-45e6-8ec8-e19730c248f1"}
R["size"] = {
    "cases_po_items": N, "events": E, "activities": len(act_names),
    "purchase_documents": len({c["attrs"].get("Purchasing Document") for c in cases}),
    "vendors": len({c["attrs"].get("Vendor") for c in cases}),
    "events_per_case_median": statistics.median(len(c["acts"]) for c in cases),
}

# who does the work today
rt_counts, people, batch = collections.Counter(), set(), set()
human_per_case = []
for c in cases:
    h = 0
    for t, r in zip(c["rt"], c["res"]):
        rt_counts[t] += 1
        if t == "human":
            h += 1
            people.add(r)
        elif t == "batch":
            batch.add(r)
    human_per_case.append(h)
hp = sorted(human_per_case)
R["who_does_the_work"] = {
    "event_share": {k: round(v / E, 4) for k, v in rt_counts.items()},
    "batch_share_of_events_with_a_named_user": round(rt_counts["batch"] / (rt_counts["batch"] + rt_counts["human"]), 4),
    "distinct_people": len(people), "distinct_batch_users": len(batch),
    "cases_with_no_human_event_share": round(sum(1 for h in hp if h == 0) / N, 4),
    "human_events_per_case_median": hp[N // 2],
}


def concentration(keys):
    cnt = collections.Counter(keys)
    total = len(keys)
    ranked = cnt.most_common()
    cum, needed, topk = 0, {}, {}
    for i, (_, n) in enumerate(ranked, 1):
        cum += n
        for t in (0.5, 0.8, 0.9, 0.95, 0.99):
            if t not in needed and cum / total >= t:
                needed[str(t)] = i
        if i in (1, 3, 5, 10, 20, 50, 100):
            topk[str(i)] = round(cum / total, 4)
    once = sum(1 for _, n in ranked if n == 1)
    return {"cases": total, "classes": len(ranked), "top_k_coverage": topk, "classes_needed_for_coverage": needed,
            "classes_seen_once": once, "share_of_cases_in_classes_seen_once": round(once / total, 4)}


variants = [tuple(c["acts"]) for c in cases]
actsets = [frozenset(c["acts"]) for c in cases]
R["paths"] = concentration(variants)
R["step_sets"] = concentration(actsets)

# variations: steps outside the commonest path of the item category
cat = [c["attrs"].get("Item Category", "?") for c in cases]
by_cat = collections.defaultdict(list)
for i in range(N):
    by_cat[cat[i]].append(i)
happy = {k: frozenset(collections.Counter(variants[i] for i in idx).most_common(1)[0][0]) for k, idx in by_cat.items()}
sig = [frozenset(actsets[i] - happy[cat[i]]) for i in range(N)]
dev = [i for i in range(N) if sig[i]]
R["variations"] = {
    "definition": "a case with at least one step that is not in the commonest path of its item category",
    "cases": len(dev), "share_of_all_cases": round(len(dev) / N, 4),
    "kinds": concentration([(cat[i], sig[i]) for i in dev]),
}
vend_all = collections.Counter(c["attrs"].get("Vendor") for c in cases)
vend_dev = collections.Counter(cases[i]["attrs"].get("Vendor") for i in dev)
k1 = max(1, round(len(vend_all) * 0.01))
R["variations"]["top_1pct_of_vendors"] = {
    "vendors": k1,
    "share_of_all_cases": round(sum(n for _, n in vend_all.most_common(k1)) / N, 4),
    "share_of_variations": round(sum(n for _, n in vend_dev.most_common(k1)) / len(dev), 4),
}
vals = sorted(c["val"] for c in cases if c["val"] is not None and c["val"] == c["val"])
q = [vals[int(len(vals) * p)] for p in (0.25, 0.5, 0.75)]
bands = collections.defaultdict(lambda: [0, 0])
for i, c in enumerate(cases):
    v = c["val"]
    if v is None or v != v:
        continue
    b = "Q1 lowest" if v <= q[0] else "Q2" if v <= q[1] else "Q3" if v <= q[2] else "Q4 highest"
    bands[b][0] += 1
    bands[b][1] += 1 if sig[i] else 0
R["variations"]["share_by_value_quarter"] = {b: round(d / n, 4) for b, (n, d) in sorted(bands.items())}

# timing
A = act_ids.get
inv, clr, rpb, create = A("Record Invoice Receipt"), A("Clear Invoice"), A("Remove Payment Block"), A("Create Purchase Order Item")
to_clear, blocked, n_inv = [], [], 0
for c in cases:
    t_inv = next((t for a, t in zip(c["acts"], c["ts"]) if a == inv and t), None)
    if t_inv is None:
        continue
    n_inv += 1
    t_clr = next((t for a, t in zip(c["acts"], c["ts"]) if a == clr and t and t >= t_inv), None)
    if t_clr is not None:
        to_clear.append((t_clr - t_inv) / 86400)
    t_rpb = next((t for a, t in zip(c["acts"], c["ts"]) if a == rpb and t and t >= t_inv), None)
    if t_rpb is not None:
        blocked.append((t_rpb - t_inv) / 86400)
R["timing"] = {
    "median_days_invoice_receipt_to_clearing": round(statistics.median(to_clear), 1),
    "share_of_invoiced_cases_with_a_payment_block_removed": round(len(blocked) / n_inv, 4),
    "median_days_until_the_block_was_removed": round(statistics.median(blocked), 1),
}


# held-out tests
def ts(y, m, d):
    return datetime(y, m, d, tzinfo=timezone.utc).timestamp()


dated = [(next((t for a, t in zip(c["acts"], c["ts"]) if a == create and t), None), i) for i, c in enumerate(cases)]
test = [i for d, i in dated if d and ts(2018, 4, 1) <= d < ts(2018, 10, 1) and clr in actsets[i]]
test_dev = [i for i in test if sig[i]]
R["held_out"] = {"test": "paid cases created 2018-04-01 to 2018-09-30", "test_cases": len(test), "test_variations": len(test_dev)}
for name, hi in (("first_30_days", ts(2018, 1, 31)), ("first_90_days", ts(2018, 4, 1))):
    train = [i for d, i in dated if d and ts(2018, 1, 1) <= d < hi]
    paths_seen = collections.Counter(variants[i] for i in train)
    sets_seen = {actsets[i] for i in train}
    kinds_seen = collections.Counter((cat[i], sig[i]) for i in train if sig[i])
    top20 = {k for k, _ in kinds_seen.most_common(20)}
    covered = sum(1 for i in test_dev if (cat[i], sig[i]) in kinds_seen)
    R["held_out"][name] = {
        "cases_watched": len(train), "paths_seen": len(paths_seen),
        "later_cases_on_a_path_already_seen": round(sum(1 for i in test if variants[i] in paths_seen) / len(test), 4),
        "later_cases_with_a_step_set_already_seen": round(sum(1 for i in test if actsets[i] in sets_seen) / len(test), 4),
        "good_turing_estimate_of_cases_on_an_unseen_path": round(sum(1 for n in paths_seen.values() if n == 1) / len(train), 4),
        "kinds_of_variation_seen": len(kinds_seen),
        "later_variations_of_a_kind_already_seen": round(covered / len(test_dev), 4),
        "later_variations_in_the_20_biggest_kinds_seen": round(sum(1 for i in test_dev if (cat[i], sig[i]) in top20) / len(test_dev), 4),
        "later_variations_covered_per_kind_seen": round(covered / len(kinds_seen), 1),
    }

with open(out_path, "w") as fh:
    fh.write(json.dumps(R, indent=1))
print(json.dumps(R, indent=1))
