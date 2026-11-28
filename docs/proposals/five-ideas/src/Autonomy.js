const AU_LEVELS = ['Shadow', 'Suggest only', 'Act with approval', 'Act unless stopped', 'Act and report'];
const AU_WEEKS = ['Oct 6', 'Oct 13', 'Oct 20', 'Oct 27', 'Nov 3', 'Nov 10', 'Nov 17', 'Nov 24'];
const AU_KINDS = [
{ name: 'Read the invoice and file it', lv: [0, 2, 4, 4, 4, 4, 4, 4], per: 93, note: '742 cases. Nothing corrected. 1 in 20 is spot-checked.' },
{ name: 'Pay a matched invoice under $2,000 from a known vendor', lv: [0, 0, 2, 2, 3, 3, 4, 4], per: 54, note: '431 cases. People agreed on 430. Spot checks: 58 of 58 right.' },
{ name: 'Pay a matched invoice of $2,000 to $10,000 from a known vendor', lv: [0, 0, 2, 2, 2, 3, 3, 3], per: 15, note: '117 in a row with no payment stopped. It moves up at the number you set.' },
{ name: 'Pay an invoice that is 2 to 5% over its PO', lv: [0, 0, 0, 2, 2, 2, 2, 2], per: 4, note: '9 approvals, each in about 11 seconds. Too few, and too fast to count.', warn: true },
{ name: 'Pay a new vendor, or more than $10,000', lv: [0, 0, 2, 2, 2, 2, 2, 2], per: 8, note: 'Held here by the admin ceiling: a person approves every one.', lock: true },
{ name: 'Send back an invoice with no PO', lv: [0, 2, 3, 4, 2, 2, 3, 3], per: 4, note: 'Stepped down on Nov 6, when a receipt was marked wrong. 31 right since.', drop: 4 },
{ name: 'Apply a credit note', lv: [0, 0, 0, 0, 0, 0, 0, 0], per: 1, note: 'Watching only. 4 seen so far. No rule yet.' }];
const AU_N = { 60: '5%', 150: '2%', 300: '1%' };
class Component extends DCLogic {
constructor(props) {
super(props);
this.state = { week: 8, playing: false, n: 150 };
}
componentWillUnmount() { clearInterval(this.timer); }
renderVals() {
const s = this.state;
const w = s.week - 1;
const last = w === 7;
const kinds = AU_KINDS.map((k, i) => {
const lv = k.lv[w];
const dropped = k.drop !== undefined && w >= k.drop && k.lv[w] < k.lv[k.drop - 1];
const justDropped = k.drop === w;
const ink = k.lock ? 'var(--text-wordmark)' : dropped ? 'var(--warning)' : 'var(--text-heading)';
return { name: k.name, level: AU_LEVELS[lv], ic: k.lock && lv === 2 ? 'ceiling' : dropped ? 'stepped down' : lv === 0 ? 'watching' : 'level', ink,
aria: k.name + ': ' + AU_LEVELS[lv] + ', level ' + (lv + 1) + ' of 5',
cells: AU_LEVELS.map((_, j) => ({ bg: j <= lv ? (dropped ? 'var(--amber-400)' : 'var(--blue-600)') : 'var(--surface-elevated)' })),
note: last ? k.note : justDropped ? 'A receipt was marked wrong. It stepped down the same day.' : (k.per * s.week) + ' cases so far.',
noteInk: (last && k.warn) || justDropped ? 'var(--warning)' : 'var(--text-wordmark)',
bt: i === 0 ? '0' : '1px solid var(--border-default)' };
});
const alone = AU_KINDS.filter((k) => k.lv[w] >= 3).length;
const tick = () => { const next = this.state.week >= 8 ? 1 : this.state.week + 1; this.setState({ week: next }); if (next === 8) { clearInterval(this.timer); this.setState({ playing: false }); } };
return {
theme: this.props.dark ? 'dark' : 'light',
levels: AU_LEVELS, kinds, week: s.week, weekLabel: 'Week of ' + AU_WEEKS[w] + ' · ' + s.week + ' of 8',
summary: alone + ' of 7 act without asking first',
playing: s.playing ? 'true' : 'false', playIc: s.playing ? 'pause' : 'play', playLabel: s.playing ? 'Pause' : 'Play 8 weeks',
togglePlay: () => { clearInterval(this.timer); if (s.playing) { this.setState({ playing: false }); return; } this.setState({ playing: true, week: 1 }); this.timer = setInterval(tick, 1100); },
setWeek: (e) => { clearInterval(this.timer); this.setState({ week: Number(e.target.value), playing: false }); },
n: s.n, cycleN: () => this.setState({ n: s.n === 60 ? 150 : s.n === 150 ? 300 : 60 }),
nMeaning: s.n + ' in a row with no miss means: 95% sure it is wrong less than ' + AU_N[s.n] + ' of the time.',
review: [
['Time on an approval, middle value', '11 seconds', true], ['Approvals that changed something', '0 of 61', true],
['Spot checks done on time', '92%', false], ['Two people agreed, on cases both saw', '19 of 20', false]
].map((r, i) => ({ k: r[0], v: r[1], ink: r[2] ? 'var(--warning)' : 'var(--text-heading)', bt: i === 0 ? '0' : '1px solid var(--border-subtle)' }))
};
}
}
