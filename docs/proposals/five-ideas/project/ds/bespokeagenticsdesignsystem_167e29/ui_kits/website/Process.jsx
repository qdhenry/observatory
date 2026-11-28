/* global React */
const PROCESS = [
  { n: "01", t: "Discovery & Mapping", p: "We embed with your team to map workflows, identify high-value automation opportunities, and quantify the ROI of each potential agent deployment." },
  { n: "02", t: "Architecture & Design", p: "Custom agent architectures designed around your data, systems, and compliance requirements. Every decision chain is transparent and auditable." },
  { n: "03", t: "Build & Train", p: "Agents are built on best-in-class foundation models, fine-tuned on your domain data, and rigorously tested against real-world edge cases." },
  { n: "04", t: "Deploy & Evolve", p: "Continuous monitoring, performance analytics, and iterative improvement. Your agents get smarter as they encounter new scenarios." },
];

function Process() {
  const { SectionHead } = window;
  return (
    <div id="process" style={{ padding: "100px 0", borderTop: "1px solid var(--border-default)" }}>
      <div style={{ maxWidth: "var(--container-max)", margin: "0 auto", padding: "0 32px" }}>
        <SectionHead label="How We Work" title="From Discovery to Deployment"
          desc="We don't sell off-the-shelf bots. Every engagement starts with understanding your operations deeply, then designing agents that scale with your business." />
        <div style={{ display: "grid", gridTemplateColumns: "repeat(4, 1fr)", gap: 20 }}>
          {PROCESS.map((s) => (
            <div key={s.n} style={{ padding: "32px 24px", border: "1px solid var(--border-default)", borderRadius: "var(--radius-lg)" }}>
              <div style={{ fontFamily: "var(--font-mono)", fontSize: 12, color: "var(--accent)", letterSpacing: "0.06em", marginBottom: 16, opacity: 0.8 }}>{s.n}</div>
              <h4 style={{ fontSize: 17, fontWeight: 700, color: "var(--text-heading)", margin: "0 0 8px", letterSpacing: "-0.01em" }}>{s.t}</h4>
              <p style={{ fontSize: 13.5, color: "var(--text-secondary)", lineHeight: 1.6, margin: 0 }}>{s.p}</p>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}

Object.assign(window, { Process });
