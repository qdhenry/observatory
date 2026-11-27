/* global React */
const { Button, Icon } = window.BespokeAgenticsDesignSystem_167e29;

function SignalMark({ size = 34 }) {
  return (
    <svg width={size} height={size} viewBox="0 0 56 56" fill="none" style={{ display: "block" }}>
      <circle cx="7" cy="51" r="5.5" fill="var(--logo-mark)" />
      <path d="M 7 35 A 16 16 0 0 1 23 51" stroke="var(--logo-mark)" strokeWidth="2.5" fill="none" strokeLinecap="round" opacity="0.85" />
      <path d="M 7 23 A 28 28 0 0 1 35 51" stroke="var(--logo-mark)" strokeWidth="1.8" fill="none" strokeLinecap="round" opacity="0.5" />
      <path d="M 7 9 A 42 42 0 0 1 49 51" stroke="var(--logo-mark)" strokeWidth="1.2" fill="none" strokeLinecap="round" opacity="0.25" />
    </svg>
  );
}

function Wordmark({ size = 16 }) {
  return (
    <div style={{ display: "flex", flexDirection: "column", alignItems: "flex-start", lineHeight: 1.1 }}>
      <span style={{ fontWeight: 800, fontSize: size, color: "var(--logo-bespoke)", letterSpacing: "-0.02em" }}>Bespoke</span>
      <span style={{ fontWeight: 400, fontSize: size, color: "var(--logo-agentics)", letterSpacing: "-0.02em" }}>Agentics</span>
    </div>
  );
}

function Nav({ theme, onToggle }) {
  return (
    <nav style={{
      position: "sticky", top: 0, zIndex: 100,
      background: "var(--surface-overlay)", backdropFilter: "blur(20px)", WebkitBackdropFilter: "blur(20px)",
      borderBottom: "1px solid var(--border-default)",
    }}>
      <div style={{
        maxWidth: "var(--container-max)", margin: "0 auto", padding: "0 32px", height: 64,
        display: "flex", alignItems: "center", justifyContent: "space-between",
      }}>
        <div style={{ display: "flex", alignItems: "flex-end", gap: 10 }}>
          <Wordmark />
          <SignalMark />
        </div>
        <div style={{ display: "flex", alignItems: "center", gap: 32 }}>
          {["Solutions", "Process", "Results"].map((l) => (
            <a key={l} href={"#" + l.toLowerCase()} style={{ fontSize: 14, color: "var(--text-secondary)", textDecoration: "none" }}>{l}</a>
          ))}
          <button onClick={onToggle} title="Toggle theme" style={{
            width: 36, height: 36, borderRadius: "var(--radius-full)", border: "1px solid var(--border-default)",
            background: "var(--surface-default)", color: "var(--text-secondary)", cursor: "pointer",
            display: "flex", alignItems: "center", justifyContent: "center",
          }}>
            <Icon name={theme === "dark" ? "moon" : "sun"} size={16} />
          </button>
          <Button variant="primary" size="sm">Get Started</Button>
        </div>
      </div>
    </nav>
  );
}

Object.assign(window, { Nav, SignalMark, Wordmark });
