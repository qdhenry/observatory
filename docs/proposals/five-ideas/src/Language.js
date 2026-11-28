const LG_OBJECTS = [
{ id: 'vendor', name: 'Vendor', count: '412 vendors', meaning: 'A company you pay. A new vendor is one with no paid invoice in the last 12 months.',
sub: '3 systems · 412 vendors', used: 'Vendor invoices (rules 2 and 3), Vendor onboarding, Purchase requests, and the Desk.',
homes: [['postgresql database', 'NetSuite reporting database', 'vendors table · 398 records'], ['google sheets', 'Vendor tracker', 'Vendors and Bank details tabs · 371 rows'], ['mail', 'ap@ inbox', '356 senders']] },
{ id: 'invoice', name: 'Invoice', count: '2,214 invoices', meaning: 'A request for payment from a vendor. A credit note is an invoice with a negative amount.',
sub: '2 systems · 2,214 invoices', used: 'Vendor invoices, Expense reports, Month-end accruals.',
homes: [['postgresql database', 'NetSuite reporting database', 'bills table · 2,214 records'], ['mail', 'ap@ inbox', '1,038 emails with a PDF']] },
{ id: 'po', name: 'Purchase order', count: '1,870 purchase orders', meaning: 'An approved promise to buy. An invoice matches a PO when the vendor and number agree and the total is within the tolerance you set.',
sub: '1 system · 1,870 purchase orders', used: 'Vendor invoices, Purchase requests.',
homes: [['postgresql database', 'NetSuite reporting database', 'purchase_orders table · 1,870 records']] },
{ id: 'payment', name: 'Payment', count: '1,932 payments', meaning: 'Money that left the company for one or more invoices.',
sub: '1 system · 1,932 payments', used: 'Vendor invoices, Month-end accruals.',
homes: [['postgresql database', 'NetSuite reporting database', 'payments table · 1,932 records']] },
{ id: 'order', name: 'Customer order', count: '18,440 orders', meaning: 'Something a customer bought, with its delivery and refund history.',
sub: '1 system · 18,440 orders', used: 'Refund requests, Shipping delays, Warranty claims.',
homes: [['mysql database', 'Support orders database', 'orders table · 18,440 records']] }];
const LG_FIELDS = [
['Name', 'NetSuite', 'Nobody', false], ['Tax ID', 'NetSuite', 'Agents see the last 4 digits', true],
['Bank account', 'Vendor tracker · Bank details', 'Agents, and everyone but Treasury', true],
['Payment terms', 'NetSuite', 'Nobody', false], ['Contact email', 'ap@ inbox', 'Nobody', false]];
const LG_MATCHES = [
{ id: 'm1', a: 'Halcyon Freight', b: 'Halcyon Freight Ltd', why: 'Same tax ID and the same address. The name differs. 6 invoices were paid under the second name.', risk: false },
{ id: 'm2', a: 'Kestrel Print', b: 'Kestrel Printing Co', why: 'Same contact email and the same bank account. The name differs.', risk: false },
{ id: 'm3', a: 'Orchard Catering', b: 'Orchard Catering & Events', why: 'Same address, but a different bank account. Observatory will not join these without you.', risk: true }];
class Component extends DCLogic {
constructor(props) {
super(props);
this.state = { sel: 'vendor', ans: {}, conflict: null };
}
renderVals() {
const s = this.state;
const left = LG_MATCHES.filter((m) => !s.ans[m.id]).length;
const todo = 9 + left;
const cur = LG_OBJECTS.filter((o) => o.id === s.sel)[0];
return {
theme: this.props.dark ? 'dark' : 'light',
stats: [{ value: '5', label: 'Things defined' }, { value: '4', label: 'Systems joined' }, { value: '94%', label: 'Matched without a person' }, { value: String(todo), label: 'Matches to confirm' }],
objects: LG_OBJECTS.map((o) => { const on = o.id === s.sel; const n = o.id === 'vendor' ? todo : 0; return { name: o.name, sub: o.sub, hasTodo: n > 0, todo: n + ' to confirm', pressed: on ? 'true' : 'false',
bg: on ? 'var(--interactive-active)' : 'var(--surface-default)', border: on ? 'var(--accent-strong)' : 'var(--border-default)', pick: () => this.setState({ sel: o.id }) }; }),
sel: { name: cur.name, count: cur.count, meaning: cur.meaning, used: cur.used, homes: cur.homes.map((h) => ({ ic: h[0], sys: h[1], what: h[2] })) },
isVendor: s.sel === 'vendor', isOther: s.sel !== 'vendor',
fields: LG_FIELDS.map((f) => ({ name: f[0], from: f[1], hidden: f[2], ic: f[3] ? 'not shared' : '', ink: f[3] ? 'var(--text-heading)' : 'var(--text-wordmark)' })),
matchNote: 'Showing 3 of ' + todo + ', least certain last',
matches: LG_MATCHES.map((m) => { const a = s.ans[m.id]; const set = (v) => () => { const ans = { ...s.ans }; if (v) ans[m.id] = v; else delete ans[m.id]; this.setState({ ans }); };
return { a: m.a, b: m.b, why: m.why, ink: m.risk ? 'var(--warning)' : 'var(--text-wordmark)', open: !a, done: !!a,
answer: a === 'same' ? 'Joined as one vendor. Every playbook now sees one history.' : 'Kept apart. Observatory will not suggest this again.', same: set('same'), diff: set('diff'), undo: set(null) }; }),
conflictOpen: !s.conflict, conflictDone: !!s.conflict, conflictA: () => this.setState({ conflict: 'a' }), conflictB: () => this.setState({ conflict: 'b' }),
conflictAnswer: s.conflict === 'a' ? 'NetSuite is the source for payment terms. The tracker is marked out of date.' : 'The Vendor tracker is the source for payment terms. NetSuite is marked out of date.'
};
}
}
