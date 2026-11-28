// Checks the proposal artboards against the spec's own design rules.
// Run with Playwright (for example the Playwright MCP's "run code" with this file) while
// `python3 -m http.server 8766` serves docs/proposals/five-ideas/prototype.
// For every artboard, in light and dark, at 1440 and 390 wide, it reports:
//   console errors, text under 12px (uppercase labels may be 11.5px), text contrast under
//   4.5 to 1 (3 to 1 for large text), and horizontal overflow of the page.
async (page) => {
  const BOARDS = ['Xray', 'Desk', 'Autonomy', 'Handover', 'Language', 'WorkMap'];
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
  for (const b of BOARDS) {
    for (const width of [1440, 390]) {
      for (const theme of ['light', 'dark']) {
        const errs = [];
        const onMsg = (m) => { if (m.type() === 'error' && !/favicon/.test((m.location() || {}).url || '')) errs.push(m.text().slice(0, 160)); };
        const onErr = (e) => errs.push('PAGEERROR ' + String(e).slice(0, 200));
        page.on('console', onMsg); page.on('pageerror', onErr);
        await page.setViewportSize({ width, height: 1000 });
        await page.goto('http://127.0.0.1:8766/' + b + '.dc.html');
        await page.waitForTimeout(1400);
        if (theme === 'dark') await page.evaluate(() => document.querySelectorAll('[data-theme]').forEach((e) => e.setAttribute('data-theme', 'dark')));
        await page.waitForTimeout(250);
        const res = await page.evaluate(audit);
        await page.screenshot({ path: SHOTS + 'p-' + b + '-' + width + '-' + theme + '.png', fullPage: true });
        page.off('console', onMsg); page.off('pageerror', onErr);
        const bad = errs.length || res.small.length || res.low.length || res.overflow > 0;
        report.push({ board: b, width, theme, height: res.height, ok: !bad, errs, small: res.small, low: res.low, overflow: res.overflow });
      }
    }
  }
  return { failing: report.filter((r) => !r.ok), passed: report.filter((r) => r.ok).length, total: report.length, heights: report.filter((r) => r.width === 1440 && r.theme === 'light').map((r) => r.board + ':' + r.height) };
}
