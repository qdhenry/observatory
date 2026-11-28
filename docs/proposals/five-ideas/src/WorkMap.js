const WM_LEVELS = [
['People only', '#94a3b8'], ['An automation you already had', '#475569'], ['Observatory watches', 'var(--blue-200)'],
['Observatory asks first', 'var(--blue-400)'], ['Acts unless stopped', 'var(--blue-600)'], ['Acts and reports', 'var(--blue-900)']];
const WM_UNITS = [
{ name: 'Accounts Payable', tiles: [
['Vendor invoices', 96, 4, '247 a month', '4 of 7 kinds of decision act without asking first.', 'Open the playbook', 'Autonomy.dc.html'],
['Expense reports', 64, 3, '103 a month', 'In rehearsal. 9 cases to review.', 'Open the playbook', 'Editor.dc.html'],
['Vendor statements', 38, 0, '32 a month', 'Found in NetSuite and the ap@ inbox. No playbook yet.', 'See what your team does', 'Xray.dc.html'],
['Vendor onboarding', 22, 2, '13 a month', 'In shadow. Agreed with your team on 91% this week.', 'Open the playbook', 'Editor.dc.html'],
['Payment runs', 12, 1, '9 a month', 'NetSuite runs these on Tuesday and Thursday.', 'See the handover', 'Handover.dc.html']] },
{ name: 'Customer Support', tiles: [
['Shipping delays', 210, 5, '1,904 a month', 'Live. Nothing waiting.', 'Open All activity', 'Live.dc.html'],
['Refund requests', 140, 4, '612 a month', 'Live. AI spend is close to its limit.', 'Open All activity', 'Live.dc.html'],
['Order address changes', 88, 0, '410 a month', 'Found in the Support orders database. No playbook yet.', 'See what your team does', 'Xray.dc.html'],
['Warranty claims', 52, 2, '74 a month', 'In shadow. Agreed on 88% this week.', 'Open All activity', 'Live.dc.html']] },
{ name: 'Procurement', tiles: [
['Purchase requests', 58, 3, '96 a month', 'Live, asking first. Overrides are rising on rule 3.', 'Open All activity', 'Live.dc.html'],
['Vendor quotes', 44, 0, '31 a month', 'In rehearsal. 4 cases to review.', 'Open the playbook', 'Editor.dc.html'],
['Contract renewals', 30, 0, '8 a month', 'A draft with 1 question to answer.', 'Open the playbook', 'Editor.dc.html']] }];
const WM_READY = {
'Vendor statements': [['check', 'success', 'The data is connected: NetSuite and the ap@ inbox.'], ['check', 'success', 'Regular: 3 paths cover 88% of statements.'], ['check', 'success', 'A mistake can be undone. Nothing is paid.']],
'Order address changes': [['check', 'success', 'The data is connected: the Support orders database.'], ['check', 'success', 'Regular: 2 paths cover 93% of requests.'], ['circle-alert', 'warning', 'Cannot be undone once the parcel has shipped.']]
};
const WM_TREND = [14, 14, 13, 13, 12, 12, 11, 10, 10, 9, 8, 8, 7, 6, 6, 5];
class Component extends DCLogic {
constructor(props) {
super(props);
this.state = { sel: 'Vendor statements' };
}
renderVals() {
const s = this.state;
let cur = null;
const units = WM_UNITS.map((u) => {
const hours = u.tiles.reduce((a, t) => a + t[1], 0);
return { name: u.name, sub: hours + ' hours a month · ' + u.tiles.length + ' kinds of work',
tiles: u.tiles.map((t) => { const on = t[0] === s.sel; if (on) cur = { t, unit: u.name };
return { name: t[0], grow: t[1], hours: t[1] + ' h', level: WM_LEVELS[t[2]][0], color: WM_LEVELS[t[2]][1], pressed: on ? 'true' : 'false',
bg: on ? 'var(--interactive-active)' : 'var(--surface-default)', border: on ? 'var(--accent-strong)' : 'var(--border-default)', pick: () => this.setState({ sel: t[0] }) }; }) };
});
const t = cur.t;
const ready = WM_READY[t[0]] || [['info', 'text-wordmark', t[4]]];
return {
theme: this.props.dark ? 'dark' : 'light', units,
facts: [
{ value: '12', label: 'kinds of work found', tipId: 'wm-tip-0', tip: 'Found by reading the systems each unit is allowed to use. 9 have a playbook. 3 do not yet.' },
{ value: '41%', label: 'of hours above the loop', tipId: 'wm-tip-1', tip: 'The share of monthly hours in work where Observatory acts and people set the rules, check samples and can stop it. In August it was 12%.' },
{ value: '5', label: 'asked per 100 cases', tipId: 'wm-tip-2', tip: 'Decisions asked of people for every 100 cases, across all units, this week.' }],
legend: WM_LEVELS.map((l) => ({ label: l[0], color: l[1] })),
sel: { name: t[0], unit: cur.unit, level: WM_LEVELS[t[2]][0], color: WM_LEVELS[t[2]][1], href: t[6], cta: t[5],
facts: [{ k: 'Volume', v: t[3] }, { k: 'People’s time', v: t[1] + ' hours a month' }],
ready: ready.map((r) => ({ ic: r[0], ink: 'var(--' + r[1] + ')', text: r[2] })) },
nexts: [
['Order address changes', '88 h a month', 'Customer Support. Connected and regular. Start by watching: a shipped parcel cannot be called back.'],
['Vendor statements', '38 h a month', 'Accounts Payable. Connected, regular, and nothing is paid, so a mistake can be undone.'],
['Payment runs', '12 h a month', 'Accounts Payable. NetSuite already does this. Watch it first, then decide whether to move it.']
].map((n, i) => ({ rank: i + 1, name: n[0], hours: n[1], why: n[2], bt: i === 0 ? '0' : '1px solid var(--border-default)' })),
trend: WM_TREND.map((v, i) => ({ h: Math.round((v / 14) * 100) + '%', bg: i === WM_TREND.length - 1 ? 'var(--blue-600)' : 'var(--blue-300)' })),
others: [
['Bill approval', 'NetSuite workflow', 'Dana Whitaker', 'neutral', 'watching', 'Watching'],
['Payment run', 'NetSuite schedule', 'Dana Whitaker', 'neutral', 'watching', 'Watching'],
['Expense reminders', 'Power Automate', 'Lee Okafor', 'neutral', 'not shared', 'Not connected'],
['W-9 chaser', 'Zapier', 'Nobody. Last edited 14 months ago.', 'warning', 'circle-alert', 'Needs an owner']
].map((o) => ({ name: o[0], tool: o[1], owner: o[2], ownerInk: o[3] === 'warning' ? 'var(--warning)' : 'var(--text-primary)', tone: o[3], ic: o[4], state: o[5] }))
};
}
}
