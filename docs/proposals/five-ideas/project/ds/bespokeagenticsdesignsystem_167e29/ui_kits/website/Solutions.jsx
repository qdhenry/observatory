/* global React */
const { Icon } = window.BespokeAgenticsDesignSystem_167e29;

const VERTICALS = [
  {
    icon: "enterprise", title: "Enterprise Operations",
    desc: "Autonomous agents that orchestrate cross-functional workflows, from procurement cycles to compliance reporting — replacing manual handoffs with intelligent decision chains.",
    caps: [
      "Multi-system data reconciliation across ERP, CRM, and BI platforms in real time",
      "Intelligent document routing that reads, classifies, and routes contracts",
      "Automated compliance monitoring with natural-language audit trails",
      "Meeting-to-action agents that convert discussions into tracked deliverables",
    ],
  },
  {
    icon: "insurance", title: "Insurance Intelligence",
    desc: "Purpose-built agents for the insurance lifecycle — underwriting, claims, and policyholder engagement — trained on industry logic and regulatory frameworks.",
    caps: [
      "Claims triage agents that assess severity and extract damage details from photos",
      "Underwriting copilots that synthesize risk profiles and medical records",
      "Policy renewal agents that identify churn risk and generate retention offers",
      "Fraud detection that cross-references claim patterns and behavioral signals",
    ],
  },
  {
    icon: "ecommerce", title: "E-Commerce Automation",
    desc: "Revenue-driving agents that optimize every stage of the customer journey — from discovery to post-purchase — adapting in real time to buyer signals.",
    caps: [
      "Dynamic pricing agents that analyze competitor data and demand curves hourly",
      "Customer support agents that resolve issues, process returns, and upsell",
      "Catalog enrichment that generates descriptions and SEO metadata at scale",
      "Inventory intelligence that predicts stockouts and automates reorders",
    ],
  },
];

function VerticalCard({ v }) {
  const [hover, setHover] = React.useState(false);
  return (
    <div
      onMouseEnter={() => setHover(true)} onMouseLeave={() => setHover(false)}
      style={{
        border: "1px solid " + (hover ? "var(--blue-900)" : "var(--border-default)"),
        borderRadius: "var(--radius-lg)", overflow: "hidden", display: "flex", flexDirection: "column",
        boxShadow: hover ? "var(--shadow-glow)" : "none", transform: hover ? "translateY(-2px)" : "none",
        transition: "all 0.3s var(--ease-standard)",
      }}>
      <div style={{ padding: "40px 28px 28px" }}>
        <div style={{
          width: 48, height: 48, background: "var(--interactive-subtle)", border: "1px solid var(--border-accent)",
          borderRadius: "var(--radius-md)", display: "flex", alignItems: "center", justifyContent: "center", marginBottom: 20,
        }}>
          <Icon name={v.icon} size={24} color="var(--accent)" />
        </div>
        <h3 style={{ fontSize: 22, fontWeight: 700, color: "var(--text-heading)", letterSpacing: "-0.01em", margin: "0 0 8px" }}>{v.title}</h3>
        <p style={{ fontSize: 14, color: "var(--text-secondary)", lineHeight: 1.65, margin: 0 }}>{v.desc}</p>
      </div>
      <div style={{ padding: "0 28px 28px", flex: 1 }}>
        {v.caps.map((c, i) => (
          <div key={i} style={{ display: "flex", gap: 10, padding: "10px 0", borderTop: i === 0 ? "none" : "1px solid var(--border-subtle)" }}>
            <span style={{ width: 5, height: 5, borderRadius: "50%", background: "var(--accent)", marginTop: 7, flexShrink: 0, opacity: 0.7 }} />
            <span style={{ fontSize: 13, color: "var(--text-secondary)", lineHeight: 1.55 }}>{c}</span>
          </div>
        ))}
      </div>
    </div>
  );
}

function SectionHead({ label, title, desc }) {
  return (
    <React.Fragment>
      <div style={{ fontFamily: "var(--font-mono)", fontSize: 11, color: "var(--accent)", letterSpacing: "0.12em", textTransform: "uppercase", marginBottom: 12 }}>{label}</div>
      <h2 style={{ fontSize: "clamp(32px, 4vw, 44px)", fontWeight: 800, color: "var(--text-heading)", letterSpacing: "-0.02em", lineHeight: 1.1, margin: "0 0 16px" }}>{title}</h2>
      {desc && <p style={{ fontSize: 17, color: "var(--text-secondary)", maxWidth: 640, lineHeight: 1.7, margin: "0 0 48px", fontWeight: 300 }}>{desc}</p>}
    </React.Fragment>
  );
}

function Solutions() {
  return (
    <div id="solutions" style={{ padding: "100px 0", borderTop: "1px solid var(--border-default)" }}>
      <div style={{ maxWidth: "var(--container-max)", margin: "0 auto", padding: "0 32px" }}>
        <SectionHead label="What We Build" title="Agentic Solutions, Tailored to Your Industry"
          desc="Every business has workflows too complex for simple rules, yet too repetitive to waste human expertise on. That's where our agents live." />
        <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr 1fr", gap: 20 }}>
          {VERTICALS.map((v) => <VerticalCard key={v.title} v={v} />)}
        </div>
      </div>
    </div>
  );
}

Object.assign(window, { Solutions, SectionHead });
