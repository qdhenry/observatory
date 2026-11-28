/* global React */
const { Button, Input, Icon } = window.BespokeAgenticsDesignSystem_167e29;

function CTA() {
  const [email, setEmail] = React.useState("");
  const [sent, setSent] = React.useState(false);
  return (
    <div id="contact" style={{ padding: "100px 0", textAlign: "center", borderTop: "1px solid var(--border-default)" }}>
      <div style={{ maxWidth: 560, margin: "0 auto", padding: "0 32px" }}>
        <div style={{ fontFamily: "var(--font-mono)", fontSize: 11, color: "var(--accent)", letterSpacing: "0.12em", textTransform: "uppercase", marginBottom: 12 }}>Get Started</div>
        <h2 style={{ fontSize: "clamp(28px, 4vw, 40px)", fontWeight: 800, color: "var(--text-heading)", letterSpacing: "-0.02em", margin: "0 0 16px" }}>
          Ready to deploy intelligence where it matters?
        </h2>
        <p style={{ fontSize: 17, color: "var(--text-secondary)", lineHeight: 1.7, margin: "0 auto 32px" }}>
          Tell us about the workflows slowing you down. We'll show you what's possible with a custom agent — and how fast we can get there.
        </p>
        {sent ? (
          <div style={{ display: "inline-flex", alignItems: "center", gap: 10, color: "var(--success)", fontFamily: "var(--font-mono)", fontSize: 14 }}>
            <Icon name="check" size={18} color="var(--success)" /> Thanks — we'll be in touch shortly.
          </div>
        ) : (
          <form onSubmit={(e) => { e.preventDefault(); if (email.trim()) setSent(true); }}
            style={{ display: "flex", gap: 12, maxWidth: 460, margin: "0 auto", alignItems: "stretch" }}>
            <div style={{ flex: 1 }}>
              <Input placeholder="Work email" type="email" value={email} onChange={(e) => setEmail(e.target.value)} />
            </div>
            <Button type="submit" variant="primary" icon={<Icon name="arrow-right" size={16} />}>Request Call</Button>
          </form>
        )}
      </div>
    </div>
  );
}

Object.assign(window, { CTA });
