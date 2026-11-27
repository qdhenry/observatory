/* global React */
function Footer() {
  const { SignalMark, Wordmark } = window;
  return (
    <footer style={{ background: "var(--surface-default)", borderTop: "1px solid var(--border-default)", padding: "48px 0" }}>
      <div style={{
        maxWidth: "var(--container-max)", margin: "0 auto", padding: "0 32px",
        display: "flex", justifyContent: "space-between", alignItems: "center", flexWrap: "wrap", gap: 20,
      }}>
        <div style={{ display: "flex", alignItems: "flex-end", gap: 10 }}>
          <Wordmark size={14} />
          <SignalMark size={24} />
        </div>
        <div style={{ fontSize: 12, color: "var(--text-muted)", fontFamily: "var(--font-mono)", letterSpacing: "0.04em" }}>
          © 2026 Bespoke Agentics. Intelligent by Design.
        </div>
      </div>
    </footer>
  );
}

Object.assign(window, { Footer });
