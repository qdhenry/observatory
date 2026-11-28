/* Setup and onboarding: screens 18 (Set up Observatory), 19 (Interviews) and 20 (Setup checklist).
   One logic class, SetupC, drives all three artboards and the unified app. It extends the unified
   app's Sub class, so its state lives under the host's state.setup.
   Every name, answer and number here is sample data. */
const SU_ORG = 'Northfield Co.';
const SU_HOST = 'observatory.northfield.example';
const SU_CODE = '7KQ4-M9TX';
const SU_STEPS = [
{ k: 'code', name: 'Setup code', ph: 0 }, { k: 'account', name: 'Your account', ph: 0 },
{ k: 'vault', name: 'Vault', ph: 1 }, { k: 'model', name: 'AI model', ph: 1 }, { k: 'signin', name: 'Sign-in', ph: 1 },
{ k: 'company', name: 'Company interview', ph: 2 }, { k: 'people', name: 'Units and people', ph: 2 }, { k: 'unit', name: 'Unit interview', ph: 2 },
{ k: 'limits', name: 'Limits', ph: 3 }, { k: 'connect', name: 'First system', ph: 3 }];
const SU_PHASES = [['Claim it', '3 min'], ['Keys and sign-in', '15 min'], ['Interviews', '25 min of yours'], ['Limits and a first system', '15 min']];
const SU_HEADS = {
code: ['Enter your setup code', 'The install printed it on the server. It works once, within 24 hours.'],
account: ['Create your account', 'You become the first org admin. Later this is the emergency account.'],
vault: ['Where should Observatory keep keys and passwords?', 'In a vault, never in Observatory’s own database.'],
model: ['Which AI model should Observatory use?', 'A hosted model, with your company’s own key.'],
signin: ['How will people sign in?', 'You can mix both: single sign-on for staff, local accounts for outsiders.'],
company: ['Tell Observatory about Northfield', 'About 20 minutes. Observatory asks, and you confirm what it understood.'],
people: ['Check the units and their leads', 'From your interview and the directory. Then send each lead their interview.'],
unit: ['Tell Observatory about Accounts Payable', 'Jordan Reyes asked you. About 20 minutes.'],
limits: ['Confirm the limits for Accounts Payable', 'Maya Chen proposed them. Only an org admin can confirm limits.'],
connect: ['Connect one system', 'So Observatory can read real records. Read only to start.']
};
const SU_PROVIDERS = [['anthropic', 'Anthropic'], ['compatible', 'An OpenAI-compatible service']];
const SU_IDPS = [['entra', 'Microsoft Entra ID'], ['google', 'Google Workspace'], ['okta', 'Okta'], ['other', 'Other OpenID Connect or SAML']];
const SU_COMPANY = [
{ q: 'In a sentence or two, what does your company do, and about how many people work there?',
  a: 'We make kitchen equipment and sell it to restaurants. About 180 people, in two offices.', c: ['We run restaurants. About 60 people, in four locations.', 'We sell software to other companies. About 300 people, all working from home.'],
  facts: [['Company', 'Northfield Co. makes kitchen equipment and sells it to restaurants'], ['People', 'About 180 people, in two offices']] },
{ q: 'Which teams do work that repeats every day or every week? Name each team and what it does.',
  a: 'Accounts Payable pays our suppliers, about 250 invoices a month. Customer Support answers questions about orders and refunds. Procurement buys parts and materials. Payroll is done by an outside firm.',
  c: ['Finance, Sales and Operations each have weekly routines.', 'Only Accounts Payable for now. The other teams come later.'],
  facts: [['Unit', 'Accounts Payable: pays vendors, about 250 invoices a month'], ['Unit', 'Customer Support: orders and refunds'], ['Unit', 'Procurement: buys parts and materials'], ['Left out', 'Payroll, done by an outside firm'], ['Word', '“Supplier” means vendor']] },
{ q: 'Who approves spending, and up to what amount?',
  a: 'Team leads approve up to $10,000. Dana Whitaker, our controller, approves up to $50,000. Anything above that goes to the CEO.',
  c: ['Any manager approves up to $5,000. The finance director approves the rest.', 'Every payment needs two people, whatever the amount.', 'We have no written limits yet.'],
  facts: [['Approval', 'Unit leads, up to $10,000'], ['Approval', 'Dana Whitaker, Controller, up to $50,000'], ['Approval', 'The CEO, above $50,000']],
  follow: { q: 'Who is the CEO? Observatory needs a name, so it knows whom to ask above $50,000.', a: 'Elena Brooks.', c: ['We have no CEO. The two owners decide together.'],
    facts: [['Approval', 'Elena Brooks, CEO, above $50,000']], replaces: 'The CEO, above $50,000' } },
{ q: 'Which systems does the company use for money, orders and email? You can attach a list or a policy instead of typing.',
  a: 'NetSuite for finance, Zendesk for support, our own orders database, and Microsoft 365 for email. Our approval policy is attached.', c: ['QuickBooks, Shopify and Gmail.', 'SAP for everything, and Outlook for email.', 'I am not sure. Ask our finance manager.'],
  file: 'Approval policy.pdf', fileInfo: '3 pages',
  facts: [['System', 'NetSuite, for finance'], ['System', 'Zendesk, for support'], ['System', 'The orders database'], ['System', 'Microsoft 365, for email'], ['From the policy', 'A payment to a new vendor needs two approvers']] }];
const SU_UNIT = [
{ q: 'What work does Accounts Payable do each week, and about how many hours does each kind take?',
  a: 'Vendor invoices take most of our time, about 25 hours a week. Vendor statements about 9 hours. Setting up new vendors about 5.', c: ['Mostly vendor invoices, about 15 hours a week. Little else repeats.', 'Invoices, expense reports and the month-end close, about 40 hours in all.'],
  facts: [['Work', 'Vendor invoices, about 25 hours a week'], ['Work', 'Vendor statements, about 9 hours a week'], ['Work', 'Vendor onboarding, about 5 hours a week']] },
{ q: 'Who in your team does what, and who approves?',
  a: 'Sam Ortiz enters and matches invoices. I approve up to $10,000, and Dana approves anything over that. Sam is on medical leave until January, so I cover for now.', c: ['I do all of it myself, and my manager approves.', 'Two specialists share the work, and I approve everything.'],
  facts: [['Person', 'Sam Ortiz enters and matches invoices'], ['Approval', 'Maya Chen, up to $10,000'], ['Approval', 'Dana Whitaker, above $10,000'], ['Person', 'Maya Chen is the backup for Sam Ortiz until January']] },
{ q: 'Which systems does your team work in? Is your procedure written down anywhere?',
  a: 'NetSuite, and the ap@ inbox where vendors send their invoices. Our procedure is attached.', c: ['Only NetSuite. Nothing is written down.', 'Spreadsheets and email. The procedure is in people\u2019s heads.'],
  file: 'AP procedure.docx', fileInfo: '6 pages',
  facts: [['System', 'NetSuite'], ['System', 'The ap@ inbox'], ['Document', 'AP procedure: 14 steps and 3 approval rules']] },
{ q: 'How far should Observatory act on its own at first? Say it in your own words. Jordan Reyes confirms the limits.',
  a: 'Ask us before every payment at first. Never more than $10,000 in one payment, and no more than $50,000 a day.', c: ['Only suggest at first. A person does every action.', 'Pay anything under $1,000 without asking, and report it.', 'I would rather Jordan Reyes decides.'],
  facts: [['Proposed limit', 'Most it may do alone: act with approval'], ['Proposed limit', 'Money per run: $10,000'], ['Proposed limit', 'Money per day: $50,000']] }];
const SU_GROUP = { Company: 'Company', People: 'Company', Unit: 'Units', 'Left out': 'Units', Work: 'Work', Approval: 'People and approvals', Person: 'People and approvals',
System: 'Systems and documents', Document: 'Systems and documents', 'From the policy': 'Systems and documents', Word: 'Words', 'Proposed limit': 'Proposed limits' };
const SU_GROUP_ORDER = ['Company', 'Units', 'Work', 'People and approvals', 'Systems and documents', 'Words', 'Proposed limits'];
const SU_UNITS = [
{ k: 'ap', name: 'Accounts Payable', does: 'Pays vendors', people: 6, leads: ['Maya Chen', 'Sam Ortiz', 'Dana Whitaker'] },
{ k: 'cs', name: 'Customer Support', does: 'Orders and refunds', people: 14, leads: ['Aisha Bello', 'Amara Osei'] },
{ k: 'proc', name: 'Procurement', does: 'Buys parts and materials', people: 5, leads: ['Priya Nair', 'Tom Okafor'] }];
const SU_LIMITS = [
{ k: 'autonomy', name: 'Most it may do alone', opts: ['Suggest only', 'Act with approval', 'Act unless stopped', 'Act and report'], from: 'Proposed by Maya Chen', first: 'Act with approval' },
{ k: 'run', name: 'Money per run', opts: ['$5,000', '$10,000', '$25,000'], from: 'Proposed by Maya Chen', first: '$10,000' },
{ k: 'day', name: 'Money per day', opts: ['$25,000', '$50,000', '$100,000'], from: 'Proposed by Maya Chen', first: '$50,000' },
{ k: 'ai', name: 'AI spend per day', opts: ['$10', '$25', '$50'], from: 'Observatory’s default for a unit this size', first: '$25' }];
const SU_SYSTEMS = [
{ k: 'netsuite', name: 'NetSuite', by: 'Named by Jordan Reyes and Maya Chen', unit: 'Accounts Payable', ic: 'table-2' },
{ k: 'inbox', name: 'The ap@ inbox', by: 'Named by Maya Chen', unit: 'Accounts Payable', ic: 'mail' },
{ k: 'zendesk', name: 'Zendesk', by: 'Named by Jordan Reyes', unit: 'Customer Support', ic: 'inbox' },
{ k: 'orders', name: 'The orders database', by: 'Named by Jordan Reyes', unit: 'Customer Support', ic: 'postgresql database' }];
const SU_CONN_STEPS = ['Kind of system', 'Details and sign-in', 'Live test', 'What agents may see', 'Units and limits', 'Trial read as an agent'];
const SU_CHECKS = [
{ said: 'About 250 invoices a month', who: 'Said by Jordan Reyes', found: 'NetSuite shows 247 bills in the last 30 days.', state: 'Matches', tone: 'success', ic: 'circle-check' },
{ said: 'Unit leads approve up to $10,000', who: 'Said by Jordan Reyes', found: 'NetSuite shows Maya Chen approved 6 bills over $10,000 last month.', state: 'Asked you on the Desk', tone: 'warning', ic: 'question' },
{ said: 'Vendor invoices take about 25 hours a week', who: 'Said by Maya Chen', found: 'Measured once Observatory watches the work.', state: 'Not checked yet', tone: 'neutral', ic: 'clock' }];
const SU_REDO = ['We grew to about 210 people and opened a third office. We also started a Sales team for quotes and orders.', 'Nothing changed. I opened this by mistake.'];
const SU_REDO_FACTS = [{ kind: 'People', was: 'About 180 people, in two offices', now: 'About 210 people, in three offices' }, { kind: 'Unit', was: '', now: 'Sales: quotes and orders' }];
const SU_ANSWER = ['Sam Ortiz enters and matches invoices.', 'I approve up to $10,000, and Dana approves anything over that.', 'Sam is on medical leave until January, so I cover for now.'];
const suPlural = (n, one, many) => n + ' ' + (n === 1 ? one : (many || one + 's'));
const suBt = (i) => (i === 0 ? '0' : '1px solid var(--border-default)');
class SetupC extends Sub {
constructor(app, key, opts) {
super(app, key);
const o = opts || {};
this.inApp = !!o.inApp;
this._t = [];
const start = o.start || 'code';
const done = start === 'done';
const upto = done ? SU_STEPS.length : Math.max(0, SU_STEPS.findIndex((x) => x.k === start));
const st = this.fresh();
if (upto > 0) this.fill(st, upto);
st.step = done ? 'connect' : start;
st.finished = done;
this.state = st;
}
componentWillUnmount() { this._t.forEach((t) => clearTimeout(t)); this._t = []; }
later(ms, fn) { this._t.push(setTimeout(fn, ms)); }
fresh() {
return { step: 'code', finished: false, done: {}, err: '',
code: '', codeErr: false, name: 'Jordan Reyes', email: 'jordan.reyes@northfield.example', passkey: false,
vault: 'bundled', kit: false, kitSaved: false, vAddr: '', vToken: '', vTest: 0,
provider: 'anthropic', key: '', mAddr: '', mTest: 0, unitSent: false, redo: '', redoDraft: '',
signin: 'sso', idp: 'entra', issuer: '', client: '', secret: '', copied: '', dir: true, sTest: 0, sFail: false,
iv: { company: this.ivFresh('company'), unit: this.ivFresh('unit') }, hand: '', handTo: 'Lee Tanaka',
leads: { ap: 'Maya Chen', cs: 'Aisha Bello', proc: 'Priya Nair' }, invites: false, outsider: false,
lim: { autonomy: 'Act with approval', run: '$10,000', day: '$50,000', ai: '$25' }, limEdit: '', limitsOk: false,
conn: 0, connPick: '',
remind: {}, admin2: '', admin2Pick: 'Lee Tanaka', sample: true, sampleAsk: false, doneOpen: false,
sel: -1, blanked: {}, blankAsk: false };
}
fill(st, upto) {
const keys = SU_STEPS.slice(0, upto).map((x) => x.k);
keys.forEach((k) => { st.done[k] = true; });
const has = (k) => keys.indexOf(k) >= 0;
if (has('code')) st.code = SU_CODE;
if (has('account')) st.passkey = true;
if (has('vault')) { st.kit = true; st.kitSaved = true; }
if (has('model')) { st.key = 'sk-sample-0000'; st.mTest = 3; }
if (has('signin')) { st.issuer = 'https://login.microsoftonline.com/northfield/v2.0'; st.client = 'observatory'; st.secret = 'sample-secret'; st.sTest = 3; }
if (has('company')) st.iv.company = this.ivFilled('company');
if (has('people')) st.invites = true;
if (has('unit')) { st.iv.unit = this.ivFilled('unit'); st.unitSent = true; }
if (has('limits')) st.limitsOk = true;
if (has('connect')) { st.conn = 6; st.connPick = 'netsuite'; }
}
/* ---------- interviews ---------- */
script(k) { return k === 'company' ? SU_COMPANY : SU_UNIT; }
who(k) { return k === 'company' ? 'Jordan Reyes' : 'Maya Chen'; }
ivFresh(k) { return { i: 0, fu: false, phase: 'ask', draft: '', file: false, pending: [], edit: -1, editVal: '', err: '', n: 0, facts: [], log: [{ who: 'obs', text: this.script(k)[0].q }] }; }
ivFilled(k) {
const sc = this.script(k);
const iv = this.ivFresh(k);
const log = [];
let facts = [];
let n = 0;
const take = (cur, fromQ) => {
n += 1;
log.push({ who: 'obs', text: cur.q }, { who: 'you', text: cur.a, file: cur.file ? cur.file + ' · ' + cur.fileInfo : '' });
if (cur.replaces) facts = facts.filter((f) => f.text !== cur.replaces);
facts = facts.concat(cur.facts.map((f) => ({ kind: f[0], text: f[1], src: this.src(f[0], false, this.who(k), n, fromQ) })));
log.push({ who: 'note', text: 'Confirmed ' + suPlural(cur.facts.length, 'fact') });
};
sc.forEach((q) => { take(q, q); if (q.follow) take(q.follow, q); });
return Object.assign(iv, { i: sc.length - 1, phase: 'done', n, facts, log });
}
src(kind, changed, who, n, q) {
if (kind === 'From the policy' || kind === 'Document') return 'From ' + q.file;
return (changed ? 'Corrected by ' : 'Said in interview by ') + who + ', answer ' + n;
}
setIv(k, p) { const s = this.state; this.setState({ iv: Object.assign({}, s.iv, { [k]: Object.assign({}, s.iv[k], p) }) }); }
cur(k) { const iv = this.state.iv[k]; const q = this.script(k)[iv.i]; return iv.fu ? q.follow : q; }
ivSend(k, picked) {
const iv = this.state.iv[k];
const cur = this.cur(k);
const text = (picked || iv.draft).trim();
if (!text) { this.setIv(k, { err: 'Pick an answer, or type your own.' }); return; }
const file = iv.file && cur.file ? cur.file + ' · ' + cur.fileInfo : '';
this.setIv(k, { log: iv.log.concat([{ who: 'you', text, file }]), phase: 'reading', err: '', draft: '' });
this.later(900, () => {
const pending = cur.facts.map((f) => ({ kind: f[0], text: f[1], isNew: f[0] === 'From the policy', changed: false }));
const fromFile = (p) => p.kind === 'From the policy' || p.kind === 'Document';
this.setIv(k, { phase: 'check', pending: iv.file || !cur.file ? pending : pending.filter((p) => !fromFile(p)) });
this.focus('su-check');
});
}
ivConfirm(k) {
const iv = this.state.iv[k];
const sc = this.script(k);
const q = sc[iv.i];
const cur = iv.fu ? q.follow : q;
const n = iv.n + 1;
let facts = cur.replaces ? iv.facts.filter((f) => f.text !== cur.replaces) : iv.facts;
facts = facts.concat(iv.pending.map((p) => ({ kind: p.kind, text: p.text, src: this.src(p.kind, p.changed, this.who(k), n, q) })));
const log = iv.log.concat([{ who: 'note', text: 'Confirmed ' + suPlural(iv.pending.length, 'fact') }]);
const p = { facts, n, pending: [], edit: -1, draft: '', file: false, err: '' };
if (!iv.fu && q.follow) Object.assign(p, { fu: true, phase: 'ask', log: log.concat([{ who: 'obs', text: q.follow.q }]) });
else if (iv.i < sc.length - 1) Object.assign(p, { i: iv.i + 1, fu: false, phase: 'ask', log: log.concat([{ who: 'obs', text: sc[iv.i + 1].q }]) });
else Object.assign(p, { phase: 'done', log });
this.setIv(k, p);
this.focus(p.phase === 'done' ? 'su-ivdone' : 'su-pick');
}
ivVals(k) {
const iv = this.state.iv[k];
const sc = this.script(k);
const cur = this.cur(k);
const last = iv.log.length - 1;
const groups = SU_GROUP_ORDER.map((g) => ({ label: g, items: iv.facts.filter((f) => SU_GROUP[f.kind] === g) })).filter((g) => g.items.length)
.map((g) => ({ label: g.label, items: g.items.map((f, j) => ({ text: f.text, src: f.src, bt: suBt(j) })) }));
return {
who: this.who(k),
thread: iv.log.map((m, j) => ({ isObs: m.who === 'obs', isYou: m.who === 'you', isNote: m.who === 'note', text: m.text, hasFile: !!m.file, file: m.file || '', enter: j === last && j > 0 ? 'a' : '' })),
ask: iv.phase === 'ask', reading: iv.phase === 'reading', check: iv.phase === 'check', done: iv.phase === 'done',
qLine: iv.phase === 'done' ? 'All ' + sc.length + ' questions answered' : 'Question ' + (iv.i + 1) + ' of ' + sc.length + (iv.fu ? ': a follow-up' : ''),
draft: iv.draft, onDraft: (e) => this.setIv(k, { draft: e.target.value, err: '' }),
choices: [cur.a].concat(cur.c || []).slice(0, 4).map((t) => ({ text: t, pick: () => this.ivSend(k, t) })),
canAttach: !!cur.file && !iv.file, attached: !!cur.file && iv.file, fileName: cur.file || '', fileInfo: cur.fileInfo || '',
attach: () => this.setIv(k, { file: true }), detach: () => this.setIv(k, { file: false }),
send: () => this.ivSend(k), err: iv.err, hasErr: !!iv.err,
pending: iv.pending.map((p, j) => ({ kind: p.kind, text: p.text, isNew: p.isNew, changed: p.changed, bt: suBt(j),
editing: iv.edit === j, notEditing: iv.edit !== j, editVal: iv.editVal, inputId: 'su-fact-' + j, changeLabel: 'Change: ' + p.text,
onEdit: (e) => this.setIv(k, { editVal: e.target.value }),
startEdit: () => { this.setIv(k, { edit: j, editVal: p.text }); this.focus('su-fact-' + j); },
cancel: () => this.setIv(k, { edit: -1 }),
dropLabel: 'Leave out: ' + p.text,
drop: () => this.setIv(k, { pending: this.state.iv[k].pending.filter((x, m) => m !== j), edit: -1 }),
save: () => { const v = this.state.iv[k].editVal.trim(); if (!v) return; const pend = this.state.iv[k].pending.slice(); pend[j] = Object.assign({}, pend[j], { text: v, changed: v !== pend[j].text || pend[j].changed }); this.setIv(k, { pending: pend, edit: -1 }); } })),
confirm: () => this.ivConfirm(k),
groups, hasFacts: iv.facts.length > 0, noFacts: iv.facts.length === 0,
count: suPlural(iv.facts.length, 'fact'),
doneLine: suPlural(iv.facts.length, 'fact') + ' confirmed by ' + this.who(k) + '.'
};
}
/* ---------- moving between steps ---------- */
focus(id) { this.later(40, () => { try { const e = document.getElementById(id); if (e) e.focus(); } catch (x) {} }); }
go(k) {
this.setState({ step: k, err: '' });
try { window.scrollTo(0, 0); } catch (x) {}
this.focus('su-h');
}
check(k) {
const s = this.state;
if (k === 'code') return s.code.replace(/\s/g, '').toUpperCase() === SU_CODE ? '' : 'code';
if (k === 'account') return s.passkey && s.name.trim() && s.email.trim() ? '' : 'Create a passkey to continue.';
if (k === 'vault') return s.vault === 'own' && s.vTest !== 3 ? 'Test your vault to continue.' : s.kitSaved ? '' : 'Save the recovery kit, then tick the box.';
if (k === 'model') return s.mTest === 3 ? '' : 'Test the model to continue.';
if (k === 'signin') return s.signin === 'local' || s.sTest === 3 ? '' : 'Finish the sign-in test with a second person to continue.';
if (k === 'company' || k === 'unit') return s.iv[k].phase === 'done' ? '' : 'Answer every question to continue.';
if (k === 'people') return s.invites ? '' : 'Send the unit interviews to continue.';
if (k === 'limits') return s.limitsOk ? '' : 'Confirm the limits to continue.';
if (k === 'connect') return s.conn === 6 ? '' : 'Connect one system to finish.';
return '';
}
next() {
const s = this.state;
const problem = this.check(s.step);
if (problem === 'code') { this.setState({ codeErr: true }); this.focus('su-code'); return; }
if (problem) { this.setState({ err: problem }); return; }
if (s.step === 'unit' && !s.unitSent) { this.setState({ unitSent: true, err: '' }); try { window.scrollTo(0, 0); } catch (x) {} this.focus('su-h'); return; }
const done = Object.assign({}, s.done, { [s.step]: true });
const i = SU_STEPS.findIndex((x) => x.k === s.step);
if (i === SU_STEPS.length - 1) { this.setState({ done, finished: true }); this.toChecklist(); return; }
this.setState({ done });
this.go(SU_STEPS[i + 1].k);
}
back() { const i = SU_STEPS.findIndex((x) => x.k === this.state.step); if (i > 0) this.go(SU_STEPS[i - 1].k); }
host(p) { this.app.setState(Object.assign({ stack: [], menu: null }, p)); try { window.scrollTo(0, 0); } catch (x) {} }
toChecklist() { if (this.inApp) this.host({ screen: 'checklist' }); }
/* ---------- simulated tests ---------- */
run(field, n, ms) { this.setState({ [field]: 1, err: '' }); for (let j = 2; j <= n; j++) this.later(ms * (j - 1), () => this.setState({ [field]: j })); }
steps(names, at) {
return names.map((t, j) => {
const n = j + 1;
const state = at >= n + 1 || (at === names.length && n === names.length) ? 'done' : at === n ? 'run' : 'wait';
return { text: t, isDone: state === 'done', isRun: state === 'run', isWait: state === 'wait', bt: suBt(j), mark: state === 'done' ? 'Done' : state === 'run' ? 'Running' : 'Not started' };
});
}
choices(list, cur, pick) {
return list.map((c) => ({ k: c[0], name: c[1], desc: c[2] || '', tag: c[3] || '', hasTag: !!c[3], checked: c[0] === cur ? 'true' : 'false', bg: c[0] === cur ? 'var(--interactive-active)' : 'var(--surface-default)', border: c[0] === cur ? 'var(--accent-strong)' : 'var(--border-default)', pick: () => pick(c[0]) }));
}
renderVals() {
const s = this.state;
const app = this.app;
const dark = app.state.dark === null || app.state.dark === undefined ? !!app.props.dark : app.state.dark;
const at = SU_STEPS.findIndex((x) => x.k === s.step);
const is = {};
SU_STEPS.forEach((x) => { is[x.k] = s.step === x.k; });
const phases = SU_PHASES.map((p, pi) => {
const steps = SU_STEPS.map((x, i) => ({ x, i })).filter((o) => o.x.ph === pi).map(({ x, i }) => {
const cur = x.k === s.step;
const ok = !!s.done[x.k];
const can = (ok || i <= at) && !cur;
return { name: x.name, cur: cur ? 'step' : 'false', can, cannot: !can,
label: x.name + (cur ? ', current step' : ok ? ', done' : ', not started'),
ic: ok ? 'check' : cur ? 'chevron-right' : 'minus', icInk: ok ? 'var(--success)' : cur ? 'var(--accent)' : 'var(--text-wordmark)',
fg: cur ? 'var(--text-heading)' : ok ? 'var(--text-primary)' : 'var(--text-wordmark)', bg: cur ? 'var(--interactive-active)' : 'transparent', w: cur ? '700' : '500',
go: () => this.go(x.k) };
});
const all = SU_STEPS.filter((x) => x.ph === pi);
const nDone = all.filter((x) => s.done[x.k]).length;
const here = SU_STEPS[Math.max(0, at)].ph === pi && !s.finished;
return { name: p[0], time: p[1], steps, ink: here ? 'var(--text-heading)' : 'var(--text-primary)',
bar: nDone === all.length ? 'var(--success)' : here || nDone ? 'var(--accent)' : 'var(--border-default)' };
});
const isUnit = s.step === 'unit';
const home = isUnit && s.unitSent;
const head = home ? ['Accounts Payable', 'Your unit is being set up. This is its home until the first process starts.'] : SU_HEADS[s.step];
const homeRow = (name, text, ok) => ({ name, text, isDone: ok, isWait: !ok });
const vaultTest = ['Reached the vault', 'The token was accepted', 'Wrote and read back a test secret'];
const modelTest = [s.provider === 'anthropic' ? 'Reached Anthropic' : 'Reached the service at your address', 'The key was accepted', 'The model answered in 1.4 seconds'];
const conn = SU_SYSTEMS.find((x) => x.k === s.connPick);
const out = {
inApp: this.inApp, standalone: !this.inApp, org: SU_ORG, host: SU_HOST,
themeLabel: dark ? 'Use the light theme' : 'Use the dark theme', themeIcon: dark ? 'sun' : 'moon',
toggleTheme: () => app.setState({ dark: !dark }),
skip: () => this.host({ screen: 'home' }),
hasPersona: at > 0, persona: isUnit ? 'Maya Chen · AP lead' : 'Jordan Reyes · Org admin',
hasNote: isUnit || s.step === 'limits',
note: home ? 'Prototype: Maya Chen\u2019s unit home, between the interview and the first process.' : isUnit ? 'Prototype: this is what Maya Chen sees after opening the invite from Jordan Reyes.' : 'Prototype: back to Jordan Reyes, the org admin.',
phases, is, title: head[0], sub: head[1], stepLine: 'Step ' + (at + 1) + ' of ' + SU_STEPS.length,
hasBack: at > 0, back: () => this.back(), next: () => this.next(),
nextLabel: s.step === 'people' ? 'See the Accounts Payable interview' : s.step === 'unit' ? (s.unitSent ? 'Continue as Jordan Reyes' : 'Send to Jordan Reyes') : s.step === 'connect' ? 'Finish setup' : 'Continue',
err: s.err, hasErr: !!s.err,
finishLink: !this.inApp && s.step === 'connect' && s.conn === 6, nextButton: !(!this.inApp && s.step === 'connect' && s.conn === 6),
/* code and account */
code: s.code, onCode: (e) => this.setState({ code: e.target.value, codeErr: false }), codeErr: s.codeErr, codeOk: !s.codeErr,
codeInvalid: s.codeErr ? 'true' : 'false', codeBorder: s.codeErr ? 'var(--error)' : 'var(--border-default)',
sampleCode: () => { this.setState({ code: SU_CODE, codeErr: false }); this.focus('su-code'); },
name: s.name, onName: (e) => this.setState({ name: e.target.value }), email: s.email, onEmail: (e) => this.setState({ email: e.target.value }),
passkey: s.passkey, noPasskey: !s.passkey, makePasskey: () => this.setState({ passkey: true, err: '' }),
/* vault */
vaults: this.choices([['bundled', 'Use the vault that came with the install', 'OpenBao, the open-source vault, running on this server. Found and ready.', 'If you have no vault'],
['own', 'Use your own vault', 'HashiCorp Vault or OpenBao, at an address you give.']], s.vault, (k) => this.setState({ vault: k, err: '' })),
bundled: s.vault === 'bundled', ownVault: s.vault === 'own',
kitText: s.vault === 'bundled' ? 'After a restart the vault unlocks itself, with a key kept on this server. If the server is lost or that key is damaged, the recovery kit is the only way back in. It also holds the one-time codes for your emergency account. Keep it somewhere off this server, such as a password manager or a safe. It is shown once.'
: 'The recovery kit holds the one-time codes for your emergency account. Once single sign-on works, that account needs its passkey and one of these codes. Keep the kit somewhere off this server, such as a password manager or a safe. It is shown once.',
kit: s.kit, noKit: !s.kit, getKit: () => this.setState({ kit: true }),
kitSaved: s.kitSaved ? 'true' : 'false', kitBox: s.kitSaved ? 'var(--accent-strong)' : 'transparent', kitTick: s.kitSaved ? '1' : '0', kitDisabled: !s.kit,
toggleKit: () => { if (this.state.kit) this.setState({ kitSaved: !this.state.kitSaved, err: '' }); },
vAddr: s.vAddr, onVAddr: (e) => this.setState({ vAddr: e.target.value }), vToken: s.vToken, onVToken: (e) => this.setState({ vToken: e.target.value }),
fillVault: () => this.setState({ vAddr: 'https://vault.northfield.example:8200', vToken: 'hvs.sample' }),
testVault: () => { if (!this.state.vAddr || !this.state.vToken) { this.setState({ err: 'Fill in the address and the token first.' }); return; } this.run('vTest', 3, 600); },
vTesting: s.vTest > 0, vSteps: this.steps(vaultTest, s.vTest), vDone: s.vTest === 3,
/* model */
providers: this.choices(SU_PROVIDERS, s.provider, (k) => this.setState({ provider: k, mTest: 0, err: '' })),
compatible: s.provider === 'compatible', mAddr: s.mAddr, onMAddr: (e) => this.setState({ mAddr: e.target.value, mTest: 0 }),
key: s.key, onKey: (e) => this.setState({ key: e.target.value, mTest: 0 }),
sampleKey: () => this.setState({ key: 'sk-sample-0000', mAddr: this.state.provider === 'compatible' ? 'https://models.northfield.example/v1' : this.state.mAddr, mTest: 0 }),
sampleKeyLabel: s.provider === 'compatible' ? 'Use a sample address and key' : 'Use a sample key',
testModel: () => { const t = this.state; if (!t.key || (t.provider === 'compatible' && !t.mAddr)) { this.setState({ err: t.provider === 'compatible' ? 'Fill in the address and the key, or use the sample.' : 'Paste a key, or use the sample key.' }); return; } this.run('mTest', 3, 600); },
mTesting: s.mTest > 0, mSteps: this.steps(modelTest, s.mTest), mDone: s.mTest === 3,
/* sign-in */
signins: this.choices([['sso', 'Single sign-on', 'People use their work account: Microsoft Entra ID, Google Workspace, Okta, or any OpenID Connect or SAML provider.', 'Most companies'],
['local', 'Local accounts', 'For a company with no sign-in provider. Each person gets an invite link and makes a passkey.']], s.signin, (k) => this.setState({ signin: k, err: '' })),
sso: s.signin === 'sso', local: s.signin === 'local',
idps: this.choices(SU_IDPS, s.idp, (k) => this.setState({ idp: k, sTest: 0, sFail: false })),
issuer: s.issuer, onIssuer: (e) => this.setState({ issuer: e.target.value }), client: s.client, onClient: (e) => this.setState({ client: e.target.value }),
secret: s.secret, onSecret: (e) => this.setState({ secret: e.target.value }),
fillSso: () => this.setState({ issuer: 'https://login.microsoftonline.com/northfield/v2.0', client: 'observatory', secret: 'sample-secret' }),
callback: 'https://' + SU_HOST + '/auth/callback',
copyCallback: () => this.setState({ copied: 'callback' }), callbackCopied: s.copied === 'callback', callbackLabel: s.copied === 'callback' ? 'Copied' : 'Copy',
dir: s.dir ? 'true' : 'false', dirTrack: s.dir ? 'var(--fill-primary)' : 'var(--text-wordmark)', dirKnob: s.dir ? '20px' : '2px', dirLabel: s.dir ? 'On' : 'Off',
toggleDir: () => this.setState({ dir: !this.state.dir }),
sTest: s.sTest, sNone: s.sTest === 0, sMine: s.sTest >= 1, sAsk: s.sTest === 1, sWait: s.sTest === 2, sDone: s.sTest === 3,
testMine: () => { const t = this.state; if (!t.issuer || !t.client || !t.secret) { this.setState({ err: 'Fill in the three details first, or use the sample details.' }); return; } this.setState({ sTest: 1, err: '' }); },
testSecond: () => { this.setState({ sTest: 2 }); this.later(2400, () => this.setState({ sTest: 3 })); },
sFail: s.sFail, toggleFail: () => this.setState({ sFail: !this.state.sFail }), failLabel: s.sFail ? 'Hide the failed test' : 'See what a failed test looks like',
copyNote: () => this.setState({ copied: 'note' }), noteLabel: s.copied === 'note' ? 'Copied the note for IT' : 'Copy a note for IT',
/* interviews */
company: this.ivVals('company'), unit: this.ivVals('unit'),
unitAsk: isUnit && !s.unitSent, unitHome: home,
homeRows: [
homeRow('Your interview', 'Done. ' + suPlural(s.iv.unit.facts.length, 'fact') + ' confirmed. You can reopen it when something changes.', true),
homeRow('Limits', s.limitsOk ? 'Confirmed by Jordan Reyes: ' + s.lim.autonomy.toLowerCase() + ', ' + s.lim.run + ' a run.' : 'Waiting on Jordan Reyes, who confirms what you proposed. Nothing can act until then.', s.limitsOk),
homeRow('A connected system', s.conn === 6 ? 'NetSuite is connected, read only.' : 'None yet. You named NetSuite and the ap@ inbox, and Jordan Reyes connects them.', s.conn === 6),
homeRow('First process', 'Starts when the steps above are done. Observatory will suggest vendor invoices, your largest kind of work.', false)].map((r, i) => Object.assign(r, { bt: suBt(i) })),
handOpen: s.hand === 'open', handSent: s.hand === 'sent', handNone: s.hand === '',
openHand: () => this.setState({ hand: 'open' }), closeHand: () => this.setState({ hand: '' }), sendHand: () => this.setState({ hand: 'sent' }),
handTo: s.handTo, handPeople: [['Lee Tanaka', 'Finance manager'], ['Dana Whitaker', 'Controller'], ['Elena Brooks', 'CEO']].map((p) => ({ name: p[0], role: p[1], checked: p[0] === s.handTo ? 'true' : 'false', bg: p[0] === s.handTo ? 'var(--interactive-active)' : 'var(--surface-default)', border: p[0] === s.handTo ? 'var(--accent-strong)' : 'var(--border-default)', pick: () => this.setState({ handTo: p[0] }) })),
/* units and people */
fromDir: s.signin === 'sso' && s.dir, noDir: !(s.signin === 'sso' && s.dir),
units: SU_UNITS.map((u, i) => ({ name: u.name, does: u.does, people: suPlural(u.people, 'person', 'people'), bt: suBt(i), lead: s.leads[u.k],
leads: u.leads.map((p) => ({ name: p, locked: s.invites ? 'true' : 'false', checked: p === s.leads[u.k] ? 'true' : 'false', bg: p === s.leads[u.k] ? 'var(--interactive-active)' : 'var(--surface-default)', border: p === s.leads[u.k] ? 'var(--accent-strong)' : 'var(--border-default)',
pick: () => { if (!this.state.invites) this.setState({ leads: Object.assign({}, this.state.leads, { [u.k]: p }) }); } })),
groupLabel: 'Lead of ' + u.name, sent: s.invites, notSent: !s.invites, sentLine: 'Interview sent to ' + s.leads[u.k] + ' today. A reminder follows after 3 working days.' })),
sendInvites: () => this.setState({ invites: true, err: '' }), invites: s.invites, noInvites: !s.invites,
outsider: s.outsider, noOutsider: !s.outsider, addOutsider: () => this.setState({ outsider: true }), removeOutsider: () => this.setState({ outsider: false, copied: '' }),
copyInvite: () => this.setState({ copied: 'invite' }), inviteLabel: s.copied === 'invite' ? 'Copied the invite link' : 'Copy the invite link',
/* limits */
limits: SU_LIMITS.map((l, i) => ({ name: l.name, value: s.lim[l.k], from: s.lim[l.k] === l.first ? l.from : 'Changed by Jordan Reyes from ' + l.first, bt: suBt(i), open: s.limEdit === l.k && !s.limitsOk, closed: !(s.limEdit === l.k && !s.limitsOk), canChange: !s.limitsOk,
changeLabel: 'Change ' + l.name.toLowerCase(),
toggle: () => this.setState({ limEdit: this.state.limEdit === l.k ? '' : l.k }),
opts: l.opts.map((o) => ({ name: o, checked: o === s.lim[l.k] ? 'true' : 'false', bg: o === s.lim[l.k] ? 'var(--interactive-active)' : 'var(--surface-default)', border: o === s.lim[l.k] ? 'var(--accent-strong)' : 'var(--border-default)',
pick: () => this.setState({ lim: Object.assign({}, this.state.lim, { [l.k]: o }), limEdit: '' }) })), groupLabel: l.name })),
confirmLimits: () => this.setState({ limitsOk: true, limEdit: '', err: '' }), limitsOk: s.limitsOk, limitsOpen: !s.limitsOk,
/* first system */
systems: SU_SYSTEMS.map((x, i) => ({ name: x.name, by: x.by, unit: x.unit, ic: x.ic, bt: suBt(i), picked: s.connPick === x.k, canAdd: !s.connPick, label: 'Add ' + x.name,
add: () => this.setState({ connPick: x.k, conn: 1, err: '' }),
state: s.connPick === x.k ? (s.conn === 6 ? 'Connected, read only' : 'Being added') : '' })),
connOn: !!s.connPick, connName: conn ? conn.name : '', connUnit: conn ? conn.unit : '',
connSteps: SU_CONN_STEPS.map((t, j) => { const n = j + 1; const st = s.conn === 6 || s.conn > n ? 'done' : s.conn === n && s.conn > 1 ? 'run' : n === 1 && s.conn >= 1 ? 'done' : 'wait';
return { text: t, isDone: st === 'done', isRun: st === 'run', isWait: st === 'wait', bt: suBt(j), mark: st === 'done' ? 'Done' : st === 'run' ? 'Running' : 'Not started' }; }),
connReady: s.conn === 1, connBusy: s.conn > 1 && s.conn < 6, connDone: s.conn === 6,
connFill: () => { this.setState({ conn: 2 }); [3, 4, 5, 6].forEach((n, j) => this.later(650 * (j + 1), () => this.setState({ conn: n }))); },
connCancel: () => this.setState({ connPick: '', conn: 0 }),
ck: this.ckVals()
};
return out;
}
redoSend() { this.setState({ redo: 'reading' }); this.later(900, () => { this.setState({ redo: 'check' }); this.focus('ck-redo-check'); }); }
/* ---------- screen 20: the setup checklist ---------- */
ckVals() {
const s = this.state;
const nDone = SU_STEPS.filter((x) => s.done[x.k]).length;
const nextStep = SU_STEPS.find((x) => !s.done[x.k]);
const finished = s.finished || nDone === SU_STEPS.length;
const fc = s.iv.company.facts.length;
const fu = s.iv.unit.facts.length;
const idp = (SU_IDPS.find((p) => p[0] === s.idp) || SU_IDPS[0])[1];
const prov = (SU_PROVIDERS.find((p) => p[0] === s.provider) || SU_PROVIDERS[0])[1];
const conn = SU_SYSTEMS.find((x) => x.k === s.connPick);
const lines = {
code: ['Setup code used', 'By Jordan Reyes. It cannot be used again.'],
account: ['Emergency admin account', 'Jordan Reyes. It needs the passkey and a code from the recovery kit. Each use is flagged in the audit log.'],
vault: ['Vault', s.vault === 'bundled' ? 'OpenBao on this server. Unlocks itself after a restart. Recovery kit saved.' : 'Your own vault, tested. Recovery kit saved.'],
model: ['AI model', prov + ', with your own key, tested.'],
signin: ['Sign-in', s.signin === 'sso' ? idp + ', tested with Lee Tanaka.' + (s.dir ? ' 182 people came from the directory.' : '') : 'Local accounts with passkeys. Invites are links you send.'],
company: ['Company interview', suPlural(fc, 'fact') + ' confirmed by Jordan Reyes.'],
people: ['Units and people', '3 units. Their leads were sent their interviews.'],
unit: ['Accounts Payable interview', suPlural(fu, 'fact') + ' confirmed by Maya Chen.'],
limits: ['Limits for Accounts Payable', s.lim.autonomy + ', ' + s.lim.run + ' a run, ' + s.lim.day + ' a day.'],
connect: ['First system', conn ? conn.name + ', read only, for ' + conn.unit + '.' : 'Connected.']
};
const doneRows = SU_STEPS.filter((x) => s.done[x.k]).map((x, i) => ({ name: lines[x.k][0], text: lines[x.k][1], bt: suBt(i) }));
const waits = finished ? [
{ k: 'cs', name: 'Customer Support interview', who: 'Aisha Bello, Support lead', line: 'Sent today. A reminder follows after 3 working days.' },
{ k: 'proc', name: 'Procurement interview', who: 'Priya Nair, Procurement lead', line: 'Sent today. A reminder follows after 3 working days.' }] : [];
return {
finished, unfinished: !finished,
progress: nDone + ' of ' + SU_STEPS.length + ' setup steps done.' + (nextStep ? ' Next: ' + nextStep.name.toLowerCase() + '.' : ''),
resume: () => this.host({ screen: 'setup' }),
adminLine: finished ? 'Setup is done. 2 unit interviews and 1 recommended step are still open.' : 'Setup is not finished. ' + nDone + ' of ' + SU_STEPS.length + ' steps are done.',
started: 'Started on Nov 28 by Jordan Reyes.',
waits: waits.map((w, i) => ({ name: w.name, who: w.who, bt: suBt(i), reminded: !!s.remind[w.k], notReminded: !s.remind[w.k], line: s.remind[w.k] ? 'Reminder sent just now.' : w.line,
remindLabel: 'Remind ' + w.who.split(',')[0] + ' now', remind: () => this.setState({ remind: Object.assign({}, this.state.remind, { [w.k]: true }) }) })),
hasWaits: waits.length > 0,
admin2: s.admin2, noAdmin2: !s.admin2, admin2Line: s.admin2 + ' is now an org admin. Logged.',
admin2People: ['Lee Tanaka', 'Dana Whitaker'].map((p) => ({ name: p, checked: p === s.admin2Pick ? 'true' : 'false', bg: p === s.admin2Pick ? 'var(--interactive-active)' : 'var(--surface-default)', border: p === s.admin2Pick ? 'var(--accent-strong)' : 'var(--border-default)', pick: () => this.setState({ admin2Pick: p }) })),
makeAdmin2: () => this.setState({ admin2: this.state.admin2Pick }),
admin2Button: 'Make ' + s.admin2Pick + ' an org admin',
checks: SU_CHECKS.map((c, i) => ({ said: c.said, who: c.who, found: c.found, state: c.state, ic: c.ic, ink: 'var(--' + (c.tone === 'neutral' ? 'text-wordmark' : c.tone) + ')', bt: suBt(i) })),
doneRows, doneCount: suPlural(doneRows.length, 'step') + ' done', doneOpen: s.doneOpen, doneExp: s.doneOpen ? 'true' : 'false', doneRot: s.doneOpen ? '180deg' : '0deg',
doneToggle: () => this.setState({ doneOpen: !this.state.doneOpen }), doneToggleLabel: s.doneOpen ? 'Hide the done steps' : 'Show the done steps',
sample: s.sample, noSample: !s.sample, sampleAsk: s.sampleAsk, sampleIdle: !s.sampleAsk,
askRemoveSample: () => this.setState({ sampleAsk: true }), keepSample: () => this.setState({ sampleAsk: false }), removeSample: () => this.setState({ sample: false, sampleAsk: false }),
openSample: () => this.host({ screen: 'home', unit: 'ap' }),
startFirst: () => this.host({ screen: 'describe' }),
hasAnswer: s.iv.unit.phase === 'done',
hasRedo: s.iv.company.phase === 'done', redoLine: suPlural(fc, 'fact') + ' confirmed by Jordan Reyes on Nov 28.',
redoIdle: s.redo === '', redoOpen: s.redo === 'open', redoReading: s.redo === 'reading', redoCheck: s.redo === 'check', redoDone: s.redo === 'done',
reopen: () => { this.setState({ redo: 'open', redoDraft: '' }); this.focus('ck-redo-q'); },
redoCancel: () => this.setState({ redo: '', redoDraft: '' }),
redoDraft: s.redoDraft, onRedoDraft: (e) => this.setState({ redoDraft: e.target.value }),
redoChoices: SU_REDO.map((t, j) => ({ text: t, pick: () => (j === SU_REDO.length - 1 ? this.setState({ redo: '', redoDraft: '' }) : this.redoSend()) })),
redoSend: () => { if (this.state.redoDraft.trim()) this.redoSend(); },
redoFacts: SU_REDO_FACTS.map((f, i) => ({ kind: f.kind, now: f.now, was: 'Was: ' + f.was, hasWas: !!f.was, isNew: !f.was, bt: suBt(i) })),
redoConfirm: () => { this.setState({ redo: 'done' }); this.focus('ck-redo-done'); },
answer: SU_ANSWER.map((t, j) => ({ text: s.blanked[j] ? 'Blanked out by Jordan Reyes on Nov 28.' : t, blank: !!s.blanked[j], open: !s.blanked[j],
pressed: s.sel === j ? 'true' : 'false', bg: s.sel === j ? 'var(--interactive-active)' : 'transparent', label: 'Select the passage: ' + t,
pick: () => this.setState({ sel: this.state.sel === j ? -1 : j, blankAsk: false }) })),
hasSel: s.sel >= 0 && !s.blanked[s.sel], noSel: !(s.sel >= 0 && !s.blanked[s.sel]),
blankAsk: s.blankAsk, blankIdle: !s.blankAsk, askBlank: () => this.setState({ blankAsk: true }), keepPassage: () => this.setState({ blankAsk: false }),
doBlank: () => this.setState({ blanked: Object.assign({}, this.state.blanked, { [this.state.sel]: true }), sel: -1, blankAsk: false }),
blankedAny: Object.keys(s.blanked).length > 0,
blankLog: 'Logged: Jordan Reyes blanked out a passage of answer 2 in the Accounts Payable interview. The facts drawn from it stay, and still link to the answer.'
};
}
}
