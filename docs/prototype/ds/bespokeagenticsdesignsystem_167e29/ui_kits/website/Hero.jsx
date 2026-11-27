/* global React */
const { Button, Pill, StatCard, Icon } = window.BespokeAgenticsDesignSystem_167e29;

function Hero() {
  return (
    <div style={{ padding: "140px 0 100px", textAlign: "center", position: "relative", overflow: "hidden" }}>
      <div style={{ position: "absolute", inset: 0, background: "var(--hero-gradient)", pointerEvents: "none" }} />
      <img src="../../assets/backgrounds/hero-bg-arcs.svg" alt="" aria-hidden="true"
        style={{ position: "absolute", bottom: -80, right: -40, width: 500, opacity: 0.5, pointerEvents: "none" }} />
      <div style={{ position: "relative", zIndex: 1, maxWidth: "var(--container-max)", margin: "0 auto", padding: "0 32px" }}>
        <div style={{ marginBottom: 32, display: "flex", justifyContent: "center" }}>
          <Pill status="success" pulse>Now deploying autonomous agents</Pill>
        </div>
        <h1 style={{
          fontSize: "clamp(40px, 6vw, 72px)", fontWeight: 800, color: "var(--text-heading)",
          lineHeight: 1.05, letterSpacing: "-0.03em", margin: "0 auto 24px", maxWidth: 900,
        }}>
          We build <span style={{ color: "var(--accent)" }}>intelligent agents</span> that run your business
        </h1>
        <p style={{
          fontSize: "clamp(16px, 2vw, 19px)", color: "var(--text-secondary)", maxWidth: 640,
          margin: "0 auto 40px", lineHeight: 1.7, fontWeight: 300,
        }}>
          Bespoke Agentics designs and deploys custom autonomous AI systems for enterprise, insurance,
          and e-commerce — purpose-built for the workflows that matter most to your bottom line.
        </p>
        <div style={{ display: "flex", gap: 16, justifyContent: "center", flexWrap: "wrap", marginBottom: 64 }}>
          <Button variant="primary" icon={<Icon name="arrow-right" size={16} />}>Schedule a Discovery Call</Button>
          <Button variant="secondary">Explore Solutions</Button>
        </div>
        <div style={{ display: "flex", justifyContent: "center", gap: 48, flexWrap: "wrap" }}>
          <StatCard value="87%" label="Avg. task automation" />
          <StatCard value="14x" label="Faster processing" />
          <StatCard value="$2.4M" label="Avg. annual savings" />
        </div>
      </div>
    </div>
  );
}

Object.assign(window, { Hero });
