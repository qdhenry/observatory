const XR_TOTAL = 742;
const XR_SOURCES = [
{ ic: 'postgresql database', name: 'NetSuite reporting database', n: '2,214 records' },
{ ic: 'mail', name: 'ap@ inbox', n: '1,038 emails' },
{ ic: 'google sheets', name: 'Vendor tracker', n: '412 rows' }];
const XR_ST = { rec: ['inbox', 'Received'], mat: ['link-2', 'Matched'], wait: ['user-check', 'Waiting on approval'], sch: ['calendar-check', 'Scheduled'], paid: ['circle-dollar-sign', 'Paid'], ret: ['undo-2', 'Returned to vendor'], dec: ['person', 'A person decided'] };
const XR_PATHS = [
{ id: 'match', n: 548, said: true, name: 'Matched its PO and was paid on the due date', stages: ['rec', 'mat', 'sch', 'paid'],
who: [['person', 'Sam or Lee matched it to the PO by hand.'], ['system', 'NetSuite paid it in the Tuesday or Thursday run.']],
time: '6 days from arrival to payment. A person worked on it for about 4 minutes.',
rule: 'Rule 2. If it matches a PO within 2%, schedule payment on its due date.',
cases: [['INV-2231', 'Northwind Paper · $1,240.00', 'Matched PO-884 within 0.4%. Paid on Dec 12, its due date.'], ['INV-2302', 'Kestrel Print · $1,960.00', 'Matched PO-917 within 0.9%. Paid on its due date.'], ['INV-2139', 'Northwind Paper · $860.00', 'Matched its PO exactly. Paid on its due date.']] },
{ id: 'approve', n: 63, said: true, name: 'Needed an approval first', stages: ['rec', 'mat', 'wait', 'sch', 'paid'],
who: [['person', 'Dana approved 51 of them.'], ['person', 'Lee approved 12 while Dana was out.']],
time: 'The approval took 1.4 days on average. Sam sent a reminder 14 times.',
rule: 'Rule 2, unless. If the vendor is new or the amount is over $10,000, ask Dana to approve.',
cases: [['INV-2244', 'Halcyon Freight · $18,400.00', 'New vendor, and over $10,000. Dana approved it.'], ['INV-2198', 'Meridian Labs · $12,750.00', 'Over $10,000. It waited 3 days, then Dana approved it.'], ['INV-2207', 'Kestrel Print · $11,200.00', 'Dana was out. Lee approved it.']] },
{ id: 'over', n: 90, said: false, name: 'Was 2 to 5% over its PO', stages: ['rec', 'mat', 'dec', 'sch', 'paid'],
who: [['person', 'Someone looked at each one.'], ['person', '81 were paid as they were. 9 went back to the vendor.']],
time: 'Each one waited about 4 hours for a person.',
rule: 'No rule yet. You said within 2%, so Observatory asks about these below.',
cases: [['INV-2258', 'Brightline Supply · $4,586.00', '3.1% over its PO because freight was added. Paid as it was.'], ['INV-2219', 'Northwind Paper · $2,480.00', '2.6% over its PO. Paid as it was.'], ['INV-2176', 'Kestrel Print · $915.00', '4.4% over its PO. Sent back to the vendor.']] },
{ id: 'nopo', n: 33, said: true, name: 'Had no PO and went back to the vendor', stages: ['rec', 'ret'],
who: [['person', 'Sam replied to the vendor asking for a PO number.']],
time: 'The reply went out the same day. 21 came back with a PO within a week.',
rule: 'Rule 3. If an invoice has no PO number, reply to the vendor asking for one.',
cases: [['INV-2263', 'Orchard Catering · $640.00', 'No PO number. Returned to the vendor asking for one.'], ['INV-2240', 'Halcyon Freight · $1,120.00', 'No PO number. The vendor sent one 2 days later.'], ['INV-2201', 'Meridian Labs · $3,400.00', 'No PO number. Returned to the vendor.']] },
{ id: 'rare', n: 8, said: false, name: '3 rarer paths', stages: ['rec', 'dec'],
who: [['document', '4 were credit notes. Each was applied to the vendor’s next invoice.'], ['person', '3 had new bank details. Sam sent each one to Dana.'], ['warning', '1 was paid twice, then reversed.']],
time: 'These took the longest: 9 days on average.',
rule: 'No rule yet. Observatory asks about the first two below. The double payment becomes a test case.',
cases: [['INV-2271', 'Meridian Labs · -$7,980.00', 'A credit note. Applied to the next Meridian Labs invoice.'], ['INV-2250', 'Brightline Supply · $3,310.00', 'The bank details had changed. Sam sent it to Dana.'], ['INV-2093', 'Orchard Catering · $180.00', 'Paid twice on Nov 4. Reversed on Nov 6.']] }];
const XR_GAPS = [
{ id: 'g1', q: 'You said within 2%. Your team also paid invoices that were 2 to 5% over.', sub: '81 of 90 were paid as they were. 9 went back to the vendor.',
a: ['Pay up to 5% over', 81, 3, 'Pay up to 5% over. Changed in rule 2. The 9 sent back become test cases.'], b: ['Keep 2% and ask a person', 'Keep 2%. Anything over goes to the Desk.'] },
{ id: 'g2', q: 'You said Dana approves. Lee approved while Dana was out.', sub: 'Lee approved 12 of the 63.',
a: ['Lee approves when Dana is out', 12, 1, 'Lee approves when Dana is out. Added to rule 2.'], b: ['Always wait for Dana', 'Always wait for Dana.'] },
{ id: 'g3', q: 'You did not mention credit notes. 4 arrived.', sub: 'Each time, your team applied it to the vendor’s next invoice.',
a: ['Do the same', 4, 1, 'Apply a credit note to the vendor’s next invoice. Added as rule 5.'], b: ['Send them to the Desk', 'Credit notes go to the Desk.'] },
{ id: 'g4', q: 'You did not mention changed bank details. It happened 3 times.', sub: 'Each time, Sam sent the invoice to Dana before it was paid.',
a: ['Ask Dana first', 3, 1, 'Ask Dana when the bank details changed. Added to rule 2.'], b: ['Send them to the Desk', 'Changed bank details go to the Desk.'] }];
class Component extends DCLogic {
constructor(props) {
super(props);
this.state = { sel: 'match', ans: {}, cases: false };
}
renderVals() {
const s = this.state;
const pct = (n) => Math.round((n / XR_TOTAL) * 100) + '%';
const paths = XR_PATHS.map((p) => {
const on = p.id === s.sel;
return { id: p.id, name: p.name, count: p.n + ' · ' + pct(p.n), width: Math.max(2, (p.n / XR_PATHS[0].n) * 100) + '%',
fill: p.said ? 'var(--blue-600)' : 'var(--amber-400)', pressed: on ? 'true' : 'false', flow: on ? '' : 'idle',
bg: on ? 'var(--interactive-active)' : 'var(--surface-default)', border: on ? 'var(--accent-strong)' : 'var(--border-default)',
stages: p.stages.map((k, i) => ({ ic: XR_ST[k][0], label: XR_ST[k][1], arrow: i > 0 })),
pick: () => this.setState({ sel: p.id, cases: false }) };
});
const cur = XR_PATHS.filter((p) => p.id === s.sel)[0] || XR_PATHS[0];
const sel = { name: cur.name, count: cur.n + ' of ' + XR_TOTAL,
tone: cur.said ? 'success' : 'warning', badge: cur.said ? 'In what you said' : 'Not in what you said', badgeIc: cur.said ? 'check' : 'circle-alert',
who: cur.who.map((w) => ({ ic: w[0], text: w[1] })), time: cur.time, rule: cur.rule,
ruleBg: cur.said ? 'var(--surface-raised)' : 'var(--interactive-subtle)', ruleIc: cur.said ? 'rule' : 'question', ruleInk: cur.said ? 'var(--text-wordmark)' : 'var(--accent)',
cases: cur.cases.map((c) => ({ id: c[0], who: c[1], what: c[2] })) };
let same = 632; let held = 239; let open = 0;
const gaps = XR_GAPS.map((g, i) => {
const a = s.ans[g.id];
if (a === 'a') { same += g.a[1]; held += g.a[2]; }
if (!a) open += 1;
const set = (v) => () => { const ans = { ...s.ans }; if (v) ans[g.id] = v; else delete ans[g.id]; this.setState({ ans }); };
return { q: g.q, sub: g.sub, a: g.a[0], b: g.b[0], open: !a, done: !!a, answer: a === 'a' ? g.a[3] : g.b[1],
bt: i === 0 ? '0' : '1px solid var(--border-default)', pickA: set('a'), pickB: set('b'), undo: set(null) };
});
const changed = [];
if (s.ans.g1 === 'a') changed.push('pays up to 5% over');
if (s.ans.g2 === 'a') changed.push('Lee approves when Dana is out');
if (s.ans.g4 === 'a') changed.push('asks Dana when the bank details changed');
const src = { said: ['brand', 'pencil', 'From what you said'], seen: ['neutral', 'watching', 'From what your team did'], answer: ['success', 'check', 'From your answer'] };
const list = [
['Take in the invoice', 'said', '742 times', ''],
['Pay what matches', changed.length ? 'answer' : 'said', '548 times', changed.length ? 'Changed by your answers: ' + changed.join(', ') + '.' : 'It asks Dana when the vendor is new or the amount is over $10,000.'],
['Send back invoices without a PO', 'said', '33 times', ''],
['Chase slow approvals', 'seen', '14 times', 'Not in your description. Sam reminded the approver after about 3 days.']];
if (s.ans.g3 === 'a') list.push(['Apply a credit note to the next invoice', 'answer', '4 times', '', 'a']);
const rules = list.map((r, i) => ({ title: (i + 1) + ' · ' + r[0], tone: src[r[1]][0], ic: src[r[1]][1], from: src[r[1]][2], count: r[2], note: r[3], hasNote: !!r[3], enter: r[4] || '', bt: i === 0 ? '0' : '1px solid var(--border-subtle)' }));
const ask = XR_TOTAL - same;
return {
theme: this.props.dark ? 'dark' : 'light', n16: 16,
sources: XR_SOURCES, paths, sel, gaps, rules,
same: String(same), ask: String(ask), held: String(held),
barLabel: same + ' of 742 invoices decided the same way. ' + ask + ' it would ask a person about.',
openLabel: open ? open + ' open' : 'All answered', openTone: open ? 'warning' : 'success',
casesOpen: s.cases, casesExp: s.cases ? 'true' : 'false', casesRot: s.cases ? '0deg' : '-90deg',
toggleCases: () => this.setState({ cases: !s.cases }),
toAccess: () => { try { window.sessionStorage.setItem('obs-open-access', '1'); } catch (e) {} }
};
}
}
