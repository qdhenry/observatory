/* Host for one setup artboard. The unified app has its own Sub class and hosts SetupC itself. */
class Sub {
constructor(app, key) { this.app = app; this.key = key; }
get props() { return this.app.props; }
get state() { return this.app.state[this.key]; }
set state(v) { this._init = v; }
setState(p) { this.app.setState({ [this.key]: Object.assign({}, this.app.state[this.key], p) }); }
}
/*frag:setup-js*/
class Component extends DCLogic {
constructor(props) {
super(props);
this.sub = new SetupC(this, 'setup', { start: SU_START });
this.state = { dark: null, setup: this.sub._init };
}
componentWillUnmount() { this.sub.componentWillUnmount(); }
renderVals() {
const dark = this.state.dark === null ? !!this.props.dark : this.state.dark;
return { theme: dark ? 'dark' : 'light', n16: 16, n18: 18, setup: this.sub.renderVals() };
}
}
