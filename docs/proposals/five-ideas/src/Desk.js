const DK_HOLDS = [
['h1', 'Kestrel Print', '$8,960.00', 8960, 'INV-2311 · matched PO-921 exactly'],
['h2', 'Northwind Paper', '$6,412.50', 6412.5, 'INV-2309 · matched PO-918 within 0.6%'],
['h3', 'Brightline Supply', '$5,120.00', 5120, 'INV-2314 · matched PO-925 within 1.1%'],
['h4', 'Meridian Labs', '$4,780.00', 4780, 'INV-2306 · matched PO-914 exactly'],
['h5', 'Orchard Catering', '$2,905.00', 2905, 'INV-2312 · matched PO-923 within 0.3%']];
const DK_MEMBERS = [
['INV-2258', 'Brightline Supply', '$4,586.00', 4586, '3.1% over PO-871. Freight line of $138.'],
['INV-2291', 'Brightline Supply', '$2,140.00', 2140, '2.4% over PO-899. Freight line of $50.'],
['INV-2296', 'Northwind Paper', '$1,872.00', 1872, '4.8% over PO-905. Freight line of $86.'],
['INV-2299', 'Kestrel Print', '$3,015.00', 3015, 'The least alike: 2.2% over, and Kestrel has not charged freight before.', true],
['INV-2301', 'Northwind Paper', '$2,260.00', 2260, '2.7% over PO-910. Freight line of $59.'],
['INV-2303', 'Brightline Supply', '$1,985.50', 1985.5, '3.9% over PO-912. Freight line of $74.'],
['INV-2305', 'Halcyon Freight Ltd', '$2,430.00', 2430, '2.1% over PO-915. Freight line of $50.'],
['INV-2308', 'Brightline Supply', '$1,640.00', 1640, '4.2% over PO-919. Freight line of $66.'],
['INV-2310', 'Northwind Paper', '$1,551.00', 1551, '3.4% over PO-920. Freight line of $51.']];
const DK_SCOPES = [
['once', 'Just these', 'inbox', 'Nothing is saved. The next one like this comes back to the Desk.'],
['days', 'These, and any like them for 30 days', 'clock', 'Saved as a standing answer until Dec 27. Each receipt will say it followed your answer. It ends by itself.'],
['always', 'From now on', 'rule', 'Becomes an exception in rule 2, as a new playbook version. It is rehearsed on the last 30 days first.']];
const DK_SPOTS = [
{ facts: [['Invoice', 'INV-2287 · Northwind Paper · $1,318.00'], ['Purchase order', 'PO-911 · $1,300.00, so 1.4% over'], ['Goods received', 'Signed by warehouse Nov 21'], ['Vendor', 'Paid 14 times in the last 12 months'], ['Bank details', 'Unchanged since March'], ['Due', 'Dec 9']],
right: 'pay', did: 'Observatory paid it on the due date.', kind: 'fresh' },
{ facts: [['Invoice', 'INV-2250 · Brightline Supply · $3,310.00'], ['Purchase order', 'PO-871 · within 1.2%'], ['Goods received', 'Signed by warehouse Nov 12'], ['Vendor', 'Paid 31 times in the last 12 months'], ['Bank details', 'Changed 9 days before the invoice'], ['Due', 'Dec 2']],
right: 'ask', did: 'The right answer was to ask Dana, because the bank details had just changed.', kind: 'replay' },
{ facts: [['Invoice', 'INV-2294 · Orchard Catering · $640.00'], ['Purchase order', 'None in the PO field. The email says "PO 907".'], ['Goods received', 'Signed by office manager Nov 24'], ['Vendor', 'Paid 9 times in the last 12 months'], ['Bank details', 'Unchanged since January'], ['Due', 'Dec 11']],
right: 'pay', did: 'Observatory sent it back asking for a PO number. It missed the number in the email.', kind: 'miss' }];
const DK_CHOICES = [['pay', 'Pay on the due date'], ['ask', 'Ask Dana'], ['back', 'Send it back']];
const dkMoney = (n) => '$' + n.toLocaleString('en-US', { minimumFractionDigits: 2, maximumFractionDigits: 2 });
class Component extends DCLogic {
constructor(props) {
super(props);
this.state = { sel: 'group', held: {}, scope: 'days', group: null, out: false, more: false, spotAt: 0, spotAns: [], ap: false, nr: null };
}
renderVals() {
const s = this.state;
const set = (p) => this.setState(p);
const members = DK_MEMBERS.filter((m) => !(s.out && m[5]));
const nGroup = members.length;
const total = members.reduce((a, m) => a + m[3], 0);
const shown = s.more ? members : members.slice(0, 4);
const spotDone = s.spotAt >= DK_SPOTS.length;
const open = { group: !s.group, approval: !s.ap, norule: !s.nr, spot: !spotDone };
const things = (open.group ? nGroup : 0) + (open.approval ? 1 : 0) + (open.norule ? 1 : 0) + (open.spot ? DK_SPOTS.length - s.spotAt : 0);
const decisions = Object.keys(open).filter((k) => open[k]).length;
const heldN = Object.keys(s.held).filter((k) => s.held[k]).length;
const row = (id, label, tone, ic, kind, count, meta, title, sub, done) => {
const on = s.sel === id;
return { hasLabel: !!label, label, labelPad: label === 'Going ahead unless you stop it' ? '0 4px 0' : '12px 4px 0', tone, ic, kind, hasCount: !!count, count, meta, title,
sub: done || sub, subInk: done ? 'var(--success)' : 'var(--text-wordmark)', pressed: on ? 'true' : 'false',
bg: 'var(--surface-default)', ring: on ? 'inset 0 0 0 1px var(--accent-strong)' : 'none', border: on ? 'var(--accent-strong)' : 'var(--border-default)', pick: () => set({ sel: id }) };
};
const items = [
row('hold', 'Going ahead unless you stop it', 'brand', 'going ahead', 'Going ahead', '', 'in 2 h 12 min', '5 payments go out at 4:00 PM', heldN ? heldN + ' held by you. The rest go ahead.' : 'Vendor invoices · no answer needed', ''),
row('group', 'Needs an answer', 'brand', 'question', 'Question', String(nGroup), 'For Maya · oldest 1 hour ago', nGroup + ' invoices are 2 to 5% over the PO, with freight added', 'Vendor invoices · rule 2 · one answer covers them', s.group ? 'Answered' : ''),
row('approval', '', 'warning', 'approval', 'Approval', '', 'For Dana · 12 min ago', 'Approve $18,400 payment to Halcyon Freight?', 'Vendor invoices · rule 2', s.ap ? 'Approved' : ''),
row('norule', '', 'error', 'no rule', 'No rule', '', 'For Maya · yesterday', 'Credit note from Meridian Labs matched no rule', 'Vendor invoices · tell Observatory what to do', s.nr ? 'Answered' : ''),
row('spot', 'Spot check', 'neutral', 'spot check', 'Spot check', String(DK_SPOTS.length), 'For Maya · this week', 'Check 3 that Observatory handled alone', 'Picked at random from 212 this week', spotDone ? 'Done' : '')];
const scope = DK_SCOPES.filter((x) => x[0] === s.scope)[0];
const spot = DK_SPOTS[Math.min(s.spotAt, DK_SPOTS.length - 1)];
const ans = s.spotAns[s.spotAt];
const agree = ans === spot.right;
const verdicts = {
fresh: agree ? ['Observatory did the same.', 'success', 'check'] : ['Observatory did something different.', 'warning', 'circle-alert'],
replay: agree ? ['You caught it. This was a past case shown again.', 'success', 'check'] : ['This was a past case shown again, and it needed a second look.', 'warning', 'circle-alert'],
miss: agree ? ['Observatory got this one wrong. You would have paid it.', 'warning', 'circle-alert'] : ['Observatory sent this one back.', 'warning', 'circle-alert'] };
const v = verdicts[spot.kind];
const same = s.spotAns.filter((a, i) => DK_SPOTS[i] && DK_SPOTS[i].kind !== 'miss' && a === DK_SPOTS[i].right).length;
return {
theme: this.props.dark ? 'dark' : 'light', n16: 16,
headline: decisions ? decisions + (decisions === 1 ? ' decision covers ' : ' decisions cover ') + things + (things === 1 ? ' thing' : ' things') : 'Nothing needs a person',
facts: [
{ value: '5', label: 'asked per 100 cases', tipId: 'dk-tip-0', tip: 'Decisions asked of people in this unit for every 100 cases, over the last 7 days. A month ago it was 14.' },
{ value: '40', label: 'a day at most', tipId: 'dk-tip-1', tip: 'The most decisions this unit is asked in a day. Past that, Observatory holds what can wait and asks about the most urgent first. The unit lead sets it.' }],
items,
isHold: s.sel === 'hold', isGroup: s.sel === 'group', isSpot: s.sel === 'spot', isApproval: s.sel === 'approval', isNoRule: s.sel === 'norule',
holdTotal: dkMoney(DK_HOLDS.filter((h) => !s.held[h[0]]).reduce((a, h) => a + h[3], 0)) + ' going ahead',
holds: DK_HOLDS.map((h, i) => { const held = !!s.held[h[0]]; return { vendor: h[1], amount: h[2], sub: held ? 'Held. It waits for Dana.' : h[4], subInk: held ? 'var(--warning)' : 'var(--text-wordmark)',
variant: held ? 'ghost' : 'secondary', ic: held ? 'play' : 'pause', action: held ? 'Let it go' : 'Stop this one', bt: i === 0 ? '0' : '1px solid var(--border-subtle)',
toggle: () => set({ held: { ...s.held, [h[0]]: !held } }) }; }),
groupTag: nGroup + ' alike', groupTitle: 'Pay ' + nGroup + ' invoices that are 2 to 5% over the PO?', groupTotal: dkMoney(total) + ' in all',
members: shown.map((m, i) => ({ id: m[0], vendor: m[1], amount: m[2], sub: m[4], odd: !!m[5] && !s.group, plain: !(m[5] && !s.group), subInk: m[5] ? 'var(--warning)' : 'var(--text-wordmark)', bt: i === 0 ? '0' : '1px solid var(--border-subtle)' })),
hasMore: members.length > 4, moreExp: s.more ? 'true' : 'false', moreRot: s.more ? '0deg' : '-90deg', moreLabel: s.more ? 'Show fewer' : 'Show all ' + nGroup,
toggleMore: () => set({ more: !s.more }), takeOut: () => set({ out: true }),
groupOpen: !s.group, groupDone: !!s.group,
scopes: DK_SCOPES.map((x) => { const on = x[0] === s.scope; return { label: x[0] === 'once' ? 'Just these ' + nGroup : x[1], pressed: on ? 'true' : 'false', weight: on ? 600 : 400, fg: on ? '#ffffff' : 'var(--text-wordmark)', bg: on ? 'var(--fill-primary)' : 'transparent', pick: () => set({ scope: x[0] }) }; }),
scopeIc: scope[2], scopeNote: scope[3], payLabel: 'Pay all ' + nGroup,
payAll: () => set({ group: 'pay' }), sendBack: () => set({ group: 'back' }), groupUndo: () => set({ group: null }),
groupResult: s.group === 'back' ? nGroup + ' invoices sent back to their vendors.' : nGroup + ' invoices scheduled for their due dates.',
groupSaved: s.scope === 'once' ? 'Nothing was saved for next time.' : s.scope === 'days' ? 'Standing answer saved until Dec 27. Maya Chen, today at 1:48 PM.' : 'Sent to rehearsal as a change to rule 2. You will see it under Learning.',
spotStep: spotDone ? 'Done' : (s.spotAt + 1) + ' of ' + DK_SPOTS.length,
spotRunning: !spotDone, spotFinished: spotDone, spotFacts: spot.facts.map((f) => ({ k: f[0], v: f[1] })),
spotAsk: !ans, spotShown: !!ans,
spotChoices: DK_CHOICES.map((c) => ({ label: c[1], pick: () => { const a = s.spotAns.slice(); a[s.spotAt] = c[0]; set({ spotAns: a }); } })),
spotVerdict: v[0], spotInk: 'var(--' + v[1] + ')', spotIc: v[2],
spotDetail: spot.did + (spot.kind === 'miss' ? ' This becomes a correction and a test case.' : ''),
spotNextLabel: s.spotAt + 1 >= DK_SPOTS.length ? 'Finish' : 'Next one', spotNext: () => set({ spotAt: s.spotAt + 1 }),
spotHeadline: '3 checked. 1 became a correction.',
spotSummary: [
{ ic: 'check', ink: 'var(--success)', text: 'INV-2287: Observatory paid it on the due date. That was right.' },
{ ic: 'history', ink: 'var(--text-wordmark)', text: 'INV-2250: a past case shown again. It checks that the review is real.' },
{ ic: 'circle-alert', ink: 'var(--warning)', text: 'INV-2294: Observatory missed a PO number in the email. Now a correction and a test case.' }],
spotReset: () => set({ spotAt: 0, spotAns: [] }),
apOpen: !s.ap, apDone: s.ap, apApprove: () => set({ ap: true }), apUndo: () => set({ ap: false }),
nrOpen: !s.nr, nrDone: !!s.nr, nrApply: () => set({ nr: 'once' }), nrAlways: () => set({ nr: 'always' }), nrUndo: () => set({ nr: null }),
nrResult: s.nr === 'always' ? 'Applied to the next Meridian Labs invoice. Drafted as rule 5 and sent to rehearsal.' : 'Applied to the next Meridian Labs invoice.'
};
}
}
