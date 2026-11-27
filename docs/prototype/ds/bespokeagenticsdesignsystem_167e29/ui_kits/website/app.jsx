/* global React, ReactDOM */
function App() {
  const [theme, setTheme] = React.useState("dark");
  React.useEffect(() => { document.documentElement.setAttribute("data-theme", theme); }, [theme]);
  const { Nav, Hero, Solutions, Process, Results, TechStrip, CTA, Footer } = window;
  return (
    <div style={{ background: "var(--surface-page)", color: "var(--text-primary)", minHeight: "100vh", fontFamily: "var(--font-body)", transition: "background 0.3s, color 0.3s" }}>
      <Nav theme={theme} onToggle={() => setTheme((t) => (t === "dark" ? "light" : "dark"))} />
      <Hero />
      <Solutions />
      <Process />
      <Results />
      <TechStrip />
      <CTA />
      <Footer />
    </div>
  );
}
ReactDOM.createRoot(document.getElementById("root")).render(<App />);
