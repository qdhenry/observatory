/* global React */
const { Tag, Icon } = window.BespokeAgenticsDesignSystem_167e29;

const CASES = [
  { tag: "Enterprise", t: "Automated Vendor Onboarding", p: "An agent that processes vendor applications, validates compliance docs, runs background checks through integrated APIs, and generates onboarding packages — reducing a 3-week process to 48 hours.", m: "92% reduction in onboarding time" },
  { tag: "Insurance", t: "Claims Processing Copilot", p: "A multi-modal agent that ingests claim submissions, extracts damage information from photos and adjuster notes, cross-references policy terms, and generates settlement recommendations.", m: "3.2x faster claim resolution" },
  { tag: "E-Commerce", t: "Dynamic Merchandising Engine", p: "An agent that continuously analyzes conversion data, customer segments, and inventory levels to autonomously adjust product placement, pricing, and promotion across 12,000+ SKUs.", m: "23% increase in revenue per visitor" },
  { tag: "Insurance", t: "Regulatory Compliance Monitor", p: "An always-on agent that tracks regulatory changes across 50 state jurisdictions, maps policy language against new requirements, and drafts amendment recommendations.", m: "100% regulatory coverage, zero missed deadlines" },
];

function Results() {
  const { SectionHead } = window;
  return (
    <div id="results" style={{ padding: "100px 0", borderTop: "1px solid var(--border-default)" }}>
      <div style={{ maxWidth: "var(--container-max)", margin: "0 auto", padding: "0 32px" }}>
        <SectionHead label="Real Results" title="What Our Agents Deliver"
          desc="Across industries, our agents are handling real workloads and delivering measurable impact from week one." />
        <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 20 }}>
          {CASES.map((c) => (
            <div key={c.t} style={{ padding: "32px 28px", background: "var(--surface-default)", border: "1px solid var(--border-default)", borderRadius: "var(--radius-lg)" }}>
              <div style={{ marginBottom: 16 }}><Tag>{c.tag}</Tag></div>
              <h4 style={{ fontSize: 16, fontWeight: 600, color: "var(--text-heading)", margin: "0 0 8px" }}>{c.t}</h4>
              <p style={{ fontSize: 14, color: "var(--text-secondary)", lineHeight: 1.65, margin: 0 }}>{c.p}</p>
              <div style={{ display: "inline-flex", alignItems: "center", gap: 6, marginTop: 16, fontFamily: "var(--font-mono)", fontSize: 12, color: "var(--success)" }}>
                <Icon name="arrow-up" size={14} color="var(--success)" />{c.m}
              </div>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}

function TechStrip() {
  const logos = ["Claude", "GPT-4o", "LangGraph", "AWS", "Pinecone", "Temporal", "PostgreSQL"];
  return (
    <div style={{ padding: "60px 0", borderTop: "1px solid var(--border-default)", textAlign: "center" }}>
      <div style={{ maxWidth: "var(--container-max)", margin: "0 auto", padding: "0 32px" }}>
        <p style={{ fontFamily: "var(--font-mono)", fontSize: 11, color: "var(--text-muted)", letterSpacing: "0.1em", textTransform: "uppercase", marginBottom: 24 }}>Built with best-in-class infrastructure</p>
        <div style={{ display: "flex", justifyContent: "center", gap: 20, flexWrap: "wrap" }}>
          {logos.map((l) => (
            <span key={l} style={{ fontFamily: "var(--font-mono)", fontSize: 14, color: "var(--text-muted)", padding: "8px 16px", border: "1px solid var(--border-subtle)", borderRadius: "var(--radius-sm)", opacity: 0.7 }}>{l}</span>
          ))}
        </div>
      </div>
    </div>
  );
}

Object.assign(window, { Results, TechStrip });
