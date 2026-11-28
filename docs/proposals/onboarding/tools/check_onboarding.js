// Checks the setup screens against the spec's design rules, at every step of the flow.
// Run with Playwright (for example the Playwright MCP's "run code" with this file) while
// `python3 -m http.server 8767 --bind 127.0.0.1` serves docs/proposals/onboarding/project.
// For each of the 10 setup steps, the checklist and the unified app's setup screen, in light and dark,
// at 1440 and 390 wide, it reports: console errors, text under 12px (uppercase labels may be 11.5px),
// text contrast under 4.5 to 1 (3 to 1 for large text), and horizontal overflow of the page.
async (page) => {
  const BASE = 'http://127.0.0.1:8767/';
  const SHOTS = '/Users/q/Documents/Projects/BespokeAgentics-Observatory/.playwright-mcp/shots/';
  const report = [];
  const audit = () => {
    const parse = (c) => { const m = c.match(/rgba?\(([^)]+)\)/); if (!m) return null; const p = m[1].split(/[ ,/]+/).filter(Boolean).map(Number); return { r: p[0], g: p[1], b: p[2], a: p.length > 3 ? p[3] : 1 }; };
    const lum = (c) => { const f = (v) => { v /= 255; return v <= 0.03928 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4); }; return 0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b); };
    const over = (top, under) => ({ r: top.r * top.a + under.r * (1 - top.a), g: top.g * top.a + under.g * (1 - top.a), b: top.b * top.a + under.b * (1 - top.a), a: 1 });
    const bgOf = (el) => { const stack = []; for (let e = el; e; e = e.parentElement) { const cs = getComputedStyle(e); const c = parse(cs.backgroundColor); if (cs.backgroundImage && cs.backgroundImage !== 'none') { stack.push({ r: 29, g: 78, b: 216, a: 1 }); break; } if (c && c.a > 0) { stack.push(c); if (c.a === 1) break; } } let base = { r: 255, g: 255, b: 255, a: 1 }; for (let i = stack.length - 1; i >= 0; i--) base = over(stack[i], base); return base; };
    const small = [], low = [];
    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    const seen = new Set();
    for (let n = walker.nextNode(); n; n = walker.nextNode()) {
      const t = n.textContent.trim(); const el = n.parentElement;
      if (!t || !el || seen.has(el)) continue; seen.add(el);
      const cs = getComputedStyle(el); const r = el.getBoundingClientRect();
      if (r.width === 0 || r.height === 0 || cs.visibility === 'hidden' || el.closest('[role="tooltip"]') || el.closest('[data-sr]')) continue;
      const size = parseFloat(cs.fontSize); const upper = cs.textTransform === 'uppercase';
      if (size < (upper ? 11.5 : 12) - 0.01) small.push(size + 'px "' + t.slice(0, 30) + '"');
      const fg = parse(cs.color); if (!fg) continue;
      const bg = bgOf(el); const c = over(fg, bg);
      const L1 = lum(c), L2 = lum(bg); const ratio = (Math.max(L1, L2) + 0.05) / (Math.min(L1, L2) + 0.05);
      const large = size >= 24 || (size >= 18.66 && parseInt(cs.fontWeight, 10) >= 700);
      if (ratio < (large ? 3 : 4.5) - 0.005) low.push(ratio.toFixed(2) + ' "' + t.slice(0, 30) + '" ' + cs.color + ' on rgb(' + [bg.r, bg.g, bg.b].map(Math.round).join(',') + ')');
    }
    return { small: [...new Set(small)].slice(0, 8), low: [...new Set(low)].slice(0, 12), overflow: document.documentElement.scrollWidth - window.innerWidth, height: document.documentElement.scrollHeight };
  };
  const btn = (name) => page.getByRole('button', { name, exact: true }).first();
  const wait = (ms) => page.waitForTimeout(ms);
  const answer = async (n, attachAt) => {
    for (let i = 0; i < n; i++) {
      if (attachAt.indexOf(i) >= 0) await btn('Attach a document').click();
      await page.locator('[data-choice]').first().click(); await wait(1150);
      await btn('That is right').click(); await wait(250);
    }
  };
  // One action per step: what to do on that step before checking it, so the check sees the filled-in state.
  const STEPS = [
    ['code', async () => { await btn('Use the sample code').click(); }],
    ['account', async () => { await btn('Create a passkey').click(); }],
    ['vault', async () => { await btn('Download the recovery kit').click(); await page.getByRole('checkbox').click(); }],
    ['model', async () => { await btn('Use a sample key').click(); await btn('Test the model').click(); await wait(1500); }],
    ['signin', async () => { await btn('Fill in sample details').click(); await btn('Sign in with Microsoft Entra ID').click(); await btn('Send a test link to Lee Tanaka').click(); await wait(2700); await btn('See what a failed test looks like').click(); }],
    ['company', async () => { await answer(1, []); await page.locator('[data-choice]').first().click(); await wait(1150); }],
    // Question 3 has a follow-up (who is the CEO), so three more answers remain after question 2.
    ['company-done', async () => { await btn('That is right').click(); await wait(250); await answer(2, []); await answer(1, [0]); }],
    ['people', async () => { await btn('Add a local account').click(); await btn('Send the 3 unit interviews').click(); }],
    ['unit', async () => { await answer(4, [2]); }],
    ['unit-home', async () => {}],
    ['limits', async () => { await page.getByRole('button', { name: 'Change money per day' }).click(); await page.getByRole('radio', { name: '$100,000' }).click(); await btn('Confirm these limits').click(); }],
    ['connect', async () => {}]
  ];
  const NEXT = { code: 'Continue', account: 'Continue', vault: 'Continue', model: 'Continue', signin: 'Continue', 'company-done': 'Continue', people: 'See the Accounts Payable interview', unit: 'Send to Jordan Reyes', 'unit-home': 'Continue as Jordan Reyes', limits: 'Continue' };
  const run = async (label, url, width, theme, drive) => {
    const errs = [];
    const onMsg = (m) => { if (m.type() === 'error' && !/favicon/.test((m.location() || {}).url || '')) errs.push(m.text().slice(0, 160)); };
    const onErr = (e) => errs.push('PAGEERROR ' + String(e).slice(0, 200));
    page.on('console', onMsg); page.on('pageerror', onErr);
    await page.setViewportSize({ width, height: 1000 });
    await page.goto(BASE + url);
    await wait(1300);
    if (theme === 'dark') {
      const t = page.getByRole('button', { name: 'Use the dark theme' }).first();
      if (await t.count()) { await t.click(); await wait(200); } else await page.evaluate(() => document.querySelectorAll('[data-theme]').forEach((e) => e.setAttribute('data-theme', 'dark')));
    }
    const check = async (name) => {
      await wait(250);
      const res = await page.evaluate(audit);
      await page.screenshot({ path: SHOTS + 'c-' + label + '-' + name + '-' + width + '-' + theme + '.png', fullPage: true });
      const bad = errs.length || res.small.length || res.low.length || res.overflow > 0;
      report.push({ at: label + ':' + name, width, theme, height: res.height, ok: !bad, errs: errs.splice(0), small: res.small, low: res.low, overflow: res.overflow });
    };
    if (drive) {
      for (const [name, act] of STEPS) {
        await act();
        await check(name);
        if (NEXT[name]) { await btn(NEXT[name]).click(); await wait(300); }
        else if (name === 'connect') { await page.getByRole('button', { name: 'Add NetSuite' }).click(); await btn('Fill in sample details and test').click(); await wait(3200); await check('connect-done'); }
      }
    } else {
      await check('start');
    }
    page.off('console', onMsg); page.off('pageerror', onErr);
  };
  for (const [width, theme] of [[1440, 'light'], [390, 'dark'], [1440, 'dark'], [390, 'light']]) {
    await run('setup', 'Setup.dc.html', width, theme, true);
    await run('interview', 'Interview.dc.html', width, theme, false);
    await run('checklist', 'Checklist.dc.html', width, theme, false);
    await run('app', 'App.dc.html', width, theme, false);
    await run('admin', 'Admin.dc.html', width, theme, false);
  }
  return { failing: report.filter((r) => !r.ok), passed: report.filter((r) => r.ok).length, total: report.length,
    heights: report.filter((r) => r.width === 1440 && r.theme === 'light' && /start|connect-done/.test(r.at)).map((r) => r.at + ':' + r.height) };
}
