const HO_STEPS = ['The old way', 'Observatory watches', 'Observatory does it', 'Old way retired'];
const HO_STAGES = [
{ id: 'rec', ic: 'inbox', name: 'Received', was: 'an inbox rule, then Sam read each email', at: 3, max: 3,
notes: ['Sam reads each email.', 'Agreed with Sam on 240 of 247.', 'Since Oct 14. The inbox rule is still ready.', 'Since Oct 14. The inbox rule was switched off on Nov 3.'] },
{ id: 'mat', ic: 'link-2', name: 'Matched', was: 'Sam or Lee, by hand in NetSuite', at: 2, max: 3,
notes: ['Sam or Lee match by hand.', 'Agreed with the team on 242 of 247.', 'Since Oct 27. Sam and Lee can take it back today.', 'Nobody matches by hand any more.'] },
{ id: 'wait', ic: 'user-check', name: 'Waiting on approval', was: 'the NetSuite workflow "Bill approval"', at: 1, max: 2,
notes: ['NetSuite routes each approval.', 'NetSuite still routes approvals. Observatory agreed with it on 61 of 63, and shows them on the Desk.', 'Observatory asks on the Desk. NetSuite is still ready.', ''] },
{ id: 'sch', ic: 'calendar-check', name: 'Scheduled', was: 'the NetSuite payment run, Tuesday and Thursday', at: 1, max: 2,
notes: ['NetSuite runs payments twice a week.', 'Agreed with the run on 529 of 548. On 14 it would have paid earlier to keep a discount.', 'Observatory schedules. The NetSuite run is still ready.', ''] },
{ id: 'paid', ic: 'circle-dollar-sign', name: 'Paid', was: 'Dana uploads the bank file', at: 0, max: 0,
notes: ['Dana uploads the bank file. The admin ceiling keeps this with a person.', '', '', ''] }];
const HO_SOURCES = [
['document', 'AP procedure, version 7', '14 pages. 11 rules found. 9 match what people do.'],
['file-spreadsheet', 'Approval limits', 'A spreadsheet. 6 limits found.'],
['system', 'NetSuite workflow "Bill approval"', '4 steps. Runs 21 times a month.'],
['mail', 'Inbox rule "Invoices to AP"', '1 trigger. Switched off on Nov 3.']];
class Component extends DCLogic {
constructor(props) {
super(props);
this.state = { at: {}, q: null };
}
renderVals() {
const s = this.state;
const pos = (g) => (s.at[g.id] === undefined ? g.at : s.at[g.id]);
const stages = HO_STAGES.map((g, i) => {
const at = pos(g);
const locked = g.max === 0;
return { ic: g.ic, name: g.name, was: g.was, aria: 'Who does ' + g.name, bt: i === 0 ? '0' : '1px solid var(--border-default)',
note: g.notes[at], noteIc: locked ? 'ceiling' : at === 0 ? 'person' : at === 1 ? 'watching' : 'agent', noteInk: 'var(--text-wordmark)',
steps: HO_STEPS.map((label, j) => { const on = j === at; const off = j > g.max;
return { label, pressed: on ? 'true' : 'false', off, weight: on ? 600 : 400,
fg: on ? '#ffffff' : off ? 'var(--text-muted)' : 'var(--text-wordmark)', bg: on ? 'var(--fill-primary)' : 'transparent', cursor: off ? 'not-allowed' : 'pointer',
pick: () => { if (!off) this.setState({ at: { ...s.at, [g.id]: j } }); } }; }) };
});
const mine = HO_STAGES.filter((g) => pos(g) >= 2).length;
return {
theme: this.props.dark ? 'dark' : 'light', stages,
summary: 'Observatory does ' + mine + ' of 5 stages. It watches ' + HO_STAGES.filter((g) => pos(g) === 1).length + '.',
sources: HO_SOURCES.map((x) => ({ ic: x[0], name: x[1], found: x[2] })),
versions: [{ ic: 'document', who: 'The written procedure says', amount: '$5,000' }, { ic: 'system', who: 'The NetSuite workflow is set to', amount: '$10,000' }, { ic: 'person', who: 'People send Dana anything over', amount: '$10,000' }],
qOpen: !s.q, qDone: !!s.q, qLabel: s.q ? 'Answered' : '1 open', qTone: s.q ? 'success' : 'warning',
keep10: () => this.setState({ q: 'keep' }), use5: () => this.setState({ q: 'five' }),
qAnswer: s.q === 'keep' ? 'Kept at $10,000. The procedure is marked out of date, for its owner to fix.' : 'Changed to $5,000 in rule 2. 38 more invoices a month will ask for approval.'
};
}
}
