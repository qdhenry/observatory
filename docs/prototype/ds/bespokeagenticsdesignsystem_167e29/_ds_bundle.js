/* @ds-bundle: {"format":4,"namespace":"BespokeAgenticsDesignSystem_167e29","components":[{"name":"Button","sourcePath":"components/buttons/Button.jsx"},{"name":"Card","sourcePath":"components/content/Card.jsx"},{"name":"Icon","sourcePath":"components/content/Icon.jsx"},{"name":"StatCard","sourcePath":"components/content/StatCard.jsx"},{"name":"Tag","sourcePath":"components/content/Tag.jsx"},{"name":"Badge","sourcePath":"components/feedback/Badge.jsx"},{"name":"Pill","sourcePath":"components/feedback/Pill.jsx"},{"name":"Input","sourcePath":"components/forms/Input.jsx"}],"sourceHashes":{"components/buttons/Button.jsx":"83c99d4c0e5d","components/content/Card.jsx":"a28c99b447e9","components/content/Icon.jsx":"bc9732dc16da","components/content/StatCard.jsx":"2770347eccd8","components/content/Tag.jsx":"3b5de28452f5","components/feedback/Badge.jsx":"0e9016ada36f","components/feedback/Pill.jsx":"0d76b2356fa0","components/forms/Input.jsx":"5a46c9f21ef8","ui_kits/website/CTA.jsx":"c86a17d4b55f","ui_kits/website/Footer.jsx":"9ade4680eabd","ui_kits/website/Hero.jsx":"df4d305d393d","ui_kits/website/Nav.jsx":"306ac1907575","ui_kits/website/Process.jsx":"f9a0ce8901c4","ui_kits/website/Results.jsx":"c7d9063dad49","ui_kits/website/Solutions.jsx":"b7a7b10eda0b","ui_kits/website/app.jsx":"fb675990fe42"},"inlinedExternals":[],"unexposedExports":[]} */

(() => {

const __ds_ns = (window.BespokeAgenticsDesignSystem_167e29 = window.BespokeAgenticsDesignSystem_167e29 || {});

const __ds_scope = {};

(__ds_ns.__errors = __ds_ns.__errors || []);

// components/buttons/Button.jsx
try { (() => {
function _extends() { return _extends = Object.assign ? Object.assign.bind() : function (n) { for (var e = 1; e < arguments.length; e++) { var t = arguments[e]; for (var r in t) ({}).hasOwnProperty.call(t, r) && (n[r] = t[r]); } return n; }, _extends.apply(null, arguments); }
/**
 * Bespoke Agentics — Button
 * Gradient primary CTA, outlined secondary, and text ghost. Icons optional.
 */
function Button({
  children,
  variant = "primary",
  size = "md",
  icon,
  iconPosition = "end",
  disabled = false,
  type = "button",
  onClick,
  style,
  ...rest
}) {
  const sizes = {
    sm: {
      padding: "8px 20px",
      fontSize: "13px"
    },
    md: {
      padding: "14px 32px",
      fontSize: "15px"
    }
  };
  const base = {
    display: "inline-flex",
    alignItems: "center",
    justifyContent: "center",
    gap: "8px",
    fontFamily: "var(--font-body)",
    fontWeight: 500,
    letterSpacing: "0.01em",
    lineHeight: 1,
    border: "1px solid transparent",
    borderRadius: "var(--radius-sm)",
    cursor: disabled ? "not-allowed" : "pointer",
    opacity: disabled ? 0.45 : 1,
    transition: "all var(--duration-fast, 0.2s) var(--ease-standard)",
    textDecoration: "none",
    whiteSpace: "nowrap",
    ...sizes[size]
  };
  const variants = {
    primary: {
      background: "var(--gradient-brand)",
      color: "var(--text-on-brand)",
      boxShadow: "var(--shadow-cta)"
    },
    secondary: {
      background: "transparent",
      color: "var(--text-primary)",
      borderColor: "var(--border-default)"
    },
    ghost: {
      background: "transparent",
      color: "var(--accent)",
      padding: size === "sm" ? "8px 6px" : "14px 6px"
    }
  };
  return /*#__PURE__*/React.createElement("button", _extends({
    type: type,
    disabled: disabled,
    onClick: onClick,
    style: {
      ...base,
      ...variants[variant],
      ...style
    }
  }, rest), icon && iconPosition === "start" ? icon : null, children, icon && iconPosition === "end" ? icon : null);
}
Object.assign(__ds_scope, { Button });
})(); } catch (e) { __ds_ns.__errors.push({ path: "components/buttons/Button.jsx", error: String((e && e.message) || e) }); }

// components/content/Card.jsx
try { (() => {
function _extends() { return _extends = Object.assign ? Object.assign.bind() : function (n) { for (var e = 1; e < arguments.length; e++) { var t = arguments[e]; for (var r in t) ({}).hasOwnProperty.call(t, r) && (n[r] = t[r]); } return n; }, _extends.apply(null, arguments); }
/**
 * Bespoke Agentics — Card
 * Bordered surface with an accent eyebrow, serif display title, and body copy.
 * Hovers to a brand-tinted border with an ambient glow when `interactive`.
 */
function Card({
  eyebrow,
  title,
  children,
  footer,
  interactive = true,
  as: Tag = "div",
  style,
  ...rest
}) {
  const [hover, setHover] = React.useState(false);
  const on = interactive && hover;
  return /*#__PURE__*/React.createElement(Tag, _extends({
    onMouseEnter: () => setHover(true),
    onMouseLeave: () => setHover(false),
    style: {
      background: "var(--surface-default)",
      border: "1px solid " + (on ? "var(--blue-900)" : "var(--border-default)"),
      borderRadius: "var(--radius-lg)",
      padding: "var(--space-6, 24px)",
      boxShadow: on ? "var(--shadow-glow)" : "none",
      transform: on ? "translateY(-2px)" : "none",
      transition: "all var(--duration-medium, 0.3s) var(--ease-standard)",
      ...style
    }
  }, rest), eyebrow && /*#__PURE__*/React.createElement("div", {
    style: {
      fontFamily: "var(--font-body)",
      fontSize: "11px",
      fontWeight: 500,
      letterSpacing: "0.1em",
      textTransform: "uppercase",
      color: "var(--accent)",
      marginBottom: "var(--space-3, 12px)"
    }
  }, eyebrow), title && /*#__PURE__*/React.createElement("div", {
    style: {
      fontFamily: "var(--font-display)",
      fontSize: "24.8px",
      fontWeight: 700,
      letterSpacing: "-0.01em",
      lineHeight: 1.2,
      color: "var(--text-heading)",
      marginBottom: "var(--space-2, 8px)"
    }
  }, title), children && /*#__PURE__*/React.createElement("div", {
    style: {
      fontSize: "14px",
      fontWeight: 300,
      lineHeight: 1.65,
      color: "var(--text-secondary)"
    }
  }, children), footer && /*#__PURE__*/React.createElement("div", {
    style: {
      marginTop: "var(--space-5, 20px)"
    }
  }, footer));
}
Object.assign(__ds_scope, { Card });
})(); } catch (e) { __ds_ns.__errors.push({ path: "components/content/Card.jsx", error: String((e && e.message) || e) }); }

// components/content/Icon.jsx
try { (() => {
function _extends() { return _extends = Object.assign ? Object.assign.bind() : function (n) { for (var e = 1; e < arguments.length; e++) { var t = arguments[e]; for (var r in t) ({}).hasOwnProperty.call(t, r) && (n[r] = t[r]); } return n; }, _extends.apply(null, arguments); }
/**
 * Bespoke Agentics — Icon
 * Thin wrapper around the brand's line-icon set. All glyphs are 24×24,
 * 1.5px stroke, round caps/joins — matching the marketing icon language.
 * Colour follows `currentColor` by default (set via `color`).
 */
const PATHS = {
  "arrow-right": /*#__PURE__*/React.createElement("path", {
    d: "M3 8h10M9 4l4 4-4 4"
  }),
  "arrow-up": /*#__PURE__*/React.createElement("path", {
    d: "M12 19V5M6 11l6-6 6 6"
  }),
  "enterprise": /*#__PURE__*/React.createElement(React.Fragment, null, /*#__PURE__*/React.createElement("rect", {
    x: "3",
    y: "3",
    width: "7",
    height: "7",
    rx: "1"
  }), /*#__PURE__*/React.createElement("rect", {
    x: "14",
    y: "3",
    width: "7",
    height: "7",
    rx: "1"
  }), /*#__PURE__*/React.createElement("rect", {
    x: "3",
    y: "14",
    width: "7",
    height: "7",
    rx: "1"
  }), /*#__PURE__*/React.createElement("rect", {
    x: "14",
    y: "14",
    width: "7",
    height: "7",
    rx: "1"
  })),
  "insurance": /*#__PURE__*/React.createElement("path", {
    d: "M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"
  }),
  "ecommerce": /*#__PURE__*/React.createElement(React.Fragment, null, /*#__PURE__*/React.createElement("circle", {
    cx: "9",
    cy: "21",
    r: "1"
  }), /*#__PURE__*/React.createElement("circle", {
    cx: "20",
    cy: "21",
    r: "1"
  }), /*#__PURE__*/React.createElement("path", {
    d: "M1 1h4l2.68 13.39a2 2 0 002 1.61h9.72a2 2 0 002-1.61L23 6H6"
  })),
  "check": /*#__PURE__*/React.createElement("path", {
    d: "M20 6L9 17l-5-5"
  }),
  "search": /*#__PURE__*/React.createElement(React.Fragment, null, /*#__PURE__*/React.createElement("circle", {
    cx: "11",
    cy: "11",
    r: "7"
  }), /*#__PURE__*/React.createElement("path", {
    d: "M21 21l-4.3-4.3"
  })),
  "plus": /*#__PURE__*/React.createElement("path", {
    d: "M12 5v14M5 12h14"
  }),
  "moon": /*#__PURE__*/React.createElement("path", {
    d: "M21 12.79A9 9 0 1111.21 3 7 7 0 0021 12.79z"
  }),
  "sun": /*#__PURE__*/React.createElement(React.Fragment, null, /*#__PURE__*/React.createElement("circle", {
    cx: "12",
    cy: "12",
    r: "4"
  }), /*#__PURE__*/React.createElement("path", {
    d: "M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"
  })),
  "sparkles": /*#__PURE__*/React.createElement("path", {
    d: "M12 3l1.9 5.1L19 10l-5.1 1.9L12 17l-1.9-5.1L5 10l5.1-1.9L12 3z"
  }),
  "bolt": /*#__PURE__*/React.createElement("path", {
    d: "M13 2L3 14h7l-1 8 10-12h-7l1-8z"
  }),
  "node": /*#__PURE__*/React.createElement(React.Fragment, null, /*#__PURE__*/React.createElement("circle", {
    cx: "5",
    cy: "19",
    r: "2"
  }), /*#__PURE__*/React.createElement("path", {
    d: "M5 15a10 10 0 0110 10",
    transform: "translate(0 -6)"
  })),
  "menu": /*#__PURE__*/React.createElement("path", {
    d: "M4 6h16M4 12h16M4 18h16"
  }),
  "chevron-down": /*#__PURE__*/React.createElement("path", {
    d: "M6 9l6 6 6-6"
  }),
  "external": /*#__PURE__*/React.createElement(React.Fragment, null, /*#__PURE__*/React.createElement("path", {
    d: "M18 13v6a2 2 0 01-2 2H5a2 2 0 01-2-2V8a2 2 0 012-2h6"
  }), /*#__PURE__*/React.createElement("path", {
    d: "M15 3h6v6M10 14L21 3"
  }))
};
function Icon({
  name,
  size = 24,
  strokeWidth = 1.5,
  color = "currentColor",
  style,
  ...rest
}) {
  const glyph = PATHS[name] || null;
  return /*#__PURE__*/React.createElement("svg", _extends({
    width: size,
    height: size,
    viewBox: "0 0 24 24",
    fill: "none",
    stroke: color,
    strokeWidth: strokeWidth,
    strokeLinecap: "round",
    strokeLinejoin: "round",
    style: {
      display: "inline-block",
      flexShrink: 0,
      ...style
    },
    "aria-hidden": "true"
  }, rest), glyph);
}
Object.assign(__ds_scope, { Icon });
})(); } catch (e) { __ds_ns.__errors.push({ path: "components/content/Icon.jsx", error: String((e && e.message) || e) }); }

// components/content/StatCard.jsx
try { (() => {
function _extends() { return _extends = Object.assign ? Object.assign.bind() : function (n) { for (var e = 1; e < arguments.length; e++) { var t = arguments[e]; for (var r in t) ({}).hasOwnProperty.call(t, r) && (n[r] = t[r]); } return n; }, _extends.apply(null, arguments); }
/**
 * Bespoke Agentics — StatCard
 * A large tabular figure over a mono uppercase label, on a faint brand-tinted
 * surface. Used in hero stat rows and results panels.
 */
function StatCard({
  value,
  label,
  align = "center",
  style,
  ...rest
}) {
  return /*#__PURE__*/React.createElement("div", _extends({
    style: {
      textAlign: align,
      padding: "20px 28px",
      background: "var(--interactive-ghost)",
      border: "1px solid var(--stat-border, var(--border-accent))",
      borderRadius: "var(--radius-md)",
      ...style
    }
  }, rest), /*#__PURE__*/React.createElement("div", {
    style: {
      fontFamily: "var(--font-body)",
      fontSize: "36px",
      fontWeight: 800,
      letterSpacing: "-0.02em",
      lineHeight: 1.1,
      color: "var(--text-heading)"
    }
  }, value), /*#__PURE__*/React.createElement("div", {
    style: {
      fontFamily: "var(--font-mono)",
      fontSize: "11px",
      letterSpacing: "0.06em",
      textTransform: "uppercase",
      color: "var(--text-muted)",
      marginTop: "4px"
    }
  }, label));
}
Object.assign(__ds_scope, { StatCard });
})(); } catch (e) { __ds_ns.__errors.push({ path: "components/content/StatCard.jsx", error: String((e && e.message) || e) }); }

// components/content/Tag.jsx
try { (() => {
function _extends() { return _extends = Object.assign ? Object.assign.bind() : function (n) { for (var e = 1; e < arguments.length; e++) { var t = arguments[e]; for (var r in t) ({}).hasOwnProperty.call(t, r) && (n[r] = t[r]); } return n; }, _extends.apply(null, arguments); }
/**
 * Bespoke Agentics — Tag
 * Mono, uppercase, pill-shaped category label on a faint brand tint.
 * Used for solution categories, SKUs, and metadata.
 */
function Tag({
  children,
  style,
  ...rest
}) {
  return /*#__PURE__*/React.createElement("span", _extends({
    style: {
      display: "inline-flex",
      alignItems: "center",
      fontFamily: "var(--font-mono)",
      fontSize: "10px",
      letterSpacing: "0.08em",
      textTransform: "uppercase",
      color: "var(--pill-color, var(--blue-300))",
      padding: "4px 10px",
      background: "var(--interactive-subtle)",
      border: "1px solid var(--border-accent)",
      borderRadius: "var(--radius-full)",
      ...style
    }
  }, rest), children);
}
Object.assign(__ds_scope, { Tag });
})(); } catch (e) { __ds_ns.__errors.push({ path: "components/content/Tag.jsx", error: String((e && e.message) || e) }); }

// components/feedback/Badge.jsx
try { (() => {
function _extends() { return _extends = Object.assign ? Object.assign.bind() : function (n) { for (var e = 1; e < arguments.length; e++) { var t = arguments[e]; for (var r in t) ({}).hasOwnProperty.call(t, r) && (n[r] = t[r]); } return n; }, _extends.apply(null, arguments); }
/**
 * Bespoke Agentics — Badge
 * Uppercase status chip with a tinted fill + border. Semantic tones map to
 * the status palette; `brand` uses the electric-blue accent.
 */
const TONES = {
  brand: {
    color: "var(--blue-300)",
    border: "var(--border-accent)",
    bg: "var(--interactive-subtle)"
  },
  success: {
    color: "var(--success)",
    border: "rgba(74,222,128,0.15)",
    bg: "rgba(74,222,128,0.08)"
  },
  warning: {
    color: "var(--warning)",
    border: "rgba(251,191,36,0.15)",
    bg: "rgba(251,191,36,0.08)"
  },
  error: {
    color: "var(--error)",
    border: "rgba(248,113,113,0.15)",
    bg: "rgba(248,113,113,0.08)"
  },
  neutral: {
    color: "var(--text-secondary)",
    border: "var(--border-default)",
    bg: "transparent"
  }
};
function Badge({
  children,
  tone = "brand",
  style,
  ...rest
}) {
  const t = TONES[tone] || TONES.brand;
  return /*#__PURE__*/React.createElement("span", _extends({
    style: {
      display: "inline-flex",
      alignItems: "center",
      fontFamily: "var(--font-body)",
      fontSize: "11px",
      fontWeight: 500,
      letterSpacing: "0.04em",
      textTransform: "uppercase",
      padding: "6px 12px",
      color: t.color,
      border: "1px solid " + t.border,
      background: t.bg,
      borderRadius: "var(--radius-full)",
      ...style
    }
  }, rest), children);
}
Object.assign(__ds_scope, { Badge });
})(); } catch (e) { __ds_ns.__errors.push({ path: "components/feedback/Badge.jsx", error: String((e && e.message) || e) }); }

// components/feedback/Pill.jsx
try { (() => {
function _extends() { return _extends = Object.assign ? Object.assign.bind() : function (n) { for (var e = 1; e < arguments.length; e++) { var t = arguments[e]; for (var r in t) ({}).hasOwnProperty.call(t, r) && (n[r] = t[r]); } return n; }, _extends.apply(null, arguments); }
/**
 * Bespoke Agentics — Pill
 * Rounded mono status indicator with a leading status dot. Used for the hero
 * "now deploying" marker and live-state chips.
 */
const DOT = {
  success: "var(--success)",
  brand: "var(--accent)",
  warning: "var(--warning)",
  error: "var(--error)",
  idle: "var(--text-muted)"
};
function Pill({
  children,
  status = "success",
  pulse = false,
  style,
  ...rest
}) {
  return /*#__PURE__*/React.createElement("span", _extends({
    style: {
      display: "inline-flex",
      alignItems: "center",
      gap: "8px",
      fontFamily: "var(--font-mono)",
      fontSize: "12px",
      letterSpacing: "0.06em",
      color: "var(--pill-color, var(--blue-300))",
      padding: "6px 16px",
      background: "var(--interactive-subtle)",
      border: "1px solid var(--border-accent)",
      borderRadius: "var(--radius-full)",
      ...style
    }
  }, rest), /*#__PURE__*/React.createElement("span", {
    style: {
      width: "6px",
      height: "6px",
      borderRadius: "50%",
      background: DOT[status] || DOT.success,
      boxShadow: pulse ? "0 0 0 0 " + (DOT[status] || DOT.success) : "none",
      animation: pulse ? "ba-pill-pulse 1.8s ease-out infinite" : "none"
    }
  }), children, pulse && /*#__PURE__*/React.createElement("style", null, "@keyframes ba-pill-pulse{0%{box-shadow:0 0 0 0 rgba(96,165,250,.5)}70%{box-shadow:0 0 0 6px rgba(96,165,250,0)}100%{box-shadow:0 0 0 0 rgba(96,165,250,0)}}"));
}
Object.assign(__ds_scope, { Pill });
})(); } catch (e) { __ds_ns.__errors.push({ path: "components/feedback/Pill.jsx", error: String((e && e.message) || e) }); }

// components/forms/Input.jsx
try { (() => {
function _extends() { return _extends = Object.assign ? Object.assign.bind() : function (n) { for (var e = 1; e < arguments.length; e++) { var t = arguments[e]; for (var r in t) ({}).hasOwnProperty.call(t, r) && (n[r] = t[r]); } return n; }, _extends.apply(null, arguments); }
/**
 * Bespoke Agentics — Input
 * Text field on the deepest page surface with an accent focus ring/glow.
 * Optional label and leading icon.
 */
function Input({
  label,
  icon,
  value,
  onChange,
  placeholder,
  type = "text",
  disabled = false,
  id,
  style,
  ...rest
}) {
  const [focus, setFocus] = React.useState(false);
  const inputId = id || (label ? "ba-input-" + String(label).toLowerCase().replace(/\s+/g, "-") : undefined);
  return /*#__PURE__*/React.createElement("div", {
    style: {
      display: "flex",
      flexDirection: "column",
      gap: "8px",
      width: "100%"
    }
  }, label && /*#__PURE__*/React.createElement("label", {
    htmlFor: inputId,
    style: {
      fontFamily: "var(--font-mono)",
      fontSize: "11px",
      letterSpacing: "0.06em",
      textTransform: "uppercase",
      color: "var(--text-secondary)"
    }
  }, label), /*#__PURE__*/React.createElement("div", {
    style: {
      display: "flex",
      alignItems: "center",
      gap: "10px",
      background: "var(--surface-page)",
      border: "1px solid " + (focus ? "var(--accent)" : "var(--border-default)"),
      borderRadius: "var(--radius-sm)",
      padding: "0 16px",
      boxShadow: focus ? "0 0 0 3px var(--interactive-ghost)" : "none",
      transition: "border-color var(--duration-fast,0.2s), box-shadow var(--duration-fast,0.2s)",
      opacity: disabled ? 0.5 : 1
    }
  }, icon && /*#__PURE__*/React.createElement("span", {
    style: {
      color: "var(--text-muted)",
      display: "inline-flex"
    }
  }, icon), /*#__PURE__*/React.createElement("input", _extends({
    id: inputId,
    type: type,
    value: value,
    onChange: onChange,
    placeholder: placeholder,
    disabled: disabled,
    onFocus: () => setFocus(true),
    onBlur: () => setFocus(false),
    style: {
      flex: 1,
      background: "transparent",
      border: "none",
      outline: "none",
      color: "var(--text-primary)",
      fontFamily: "var(--font-body)",
      fontSize: "13.6px",
      padding: "12px 0",
      ...style
    }
  }, rest))));
}
Object.assign(__ds_scope, { Input });
})(); } catch (e) { __ds_ns.__errors.push({ path: "components/forms/Input.jsx", error: String((e && e.message) || e) }); }

// ui_kits/website/CTA.jsx
try { (() => {
/* global React */
const {
  Button,
  Input,
  Icon
} = window.BespokeAgenticsDesignSystem_167e29;
function CTA() {
  const [email, setEmail] = React.useState("");
  const [sent, setSent] = React.useState(false);
  return /*#__PURE__*/React.createElement("div", {
    id: "contact",
    style: {
      padding: "100px 0",
      textAlign: "center",
      borderTop: "1px solid var(--border-default)"
    }
  }, /*#__PURE__*/React.createElement("div", {
    style: {
      maxWidth: 560,
      margin: "0 auto",
      padding: "0 32px"
    }
  }, /*#__PURE__*/React.createElement("div", {
    style: {
      fontFamily: "var(--font-mono)",
      fontSize: 11,
      color: "var(--accent)",
      letterSpacing: "0.12em",
      textTransform: "uppercase",
      marginBottom: 12
    }
  }, "Get Started"), /*#__PURE__*/React.createElement("h2", {
    style: {
      fontSize: "clamp(28px, 4vw, 40px)",
      fontWeight: 800,
      color: "var(--text-heading)",
      letterSpacing: "-0.02em",
      margin: "0 0 16px"
    }
  }, "Ready to deploy intelligence where it matters?"), /*#__PURE__*/React.createElement("p", {
    style: {
      fontSize: 17,
      color: "var(--text-secondary)",
      lineHeight: 1.7,
      margin: "0 auto 32px"
    }
  }, "Tell us about the workflows slowing you down. We'll show you what's possible with a custom agent \u2014 and how fast we can get there."), sent ? /*#__PURE__*/React.createElement("div", {
    style: {
      display: "inline-flex",
      alignItems: "center",
      gap: 10,
      color: "var(--success)",
      fontFamily: "var(--font-mono)",
      fontSize: 14
    }
  }, /*#__PURE__*/React.createElement(Icon, {
    name: "check",
    size: 18,
    color: "var(--success)"
  }), " Thanks \u2014 we'll be in touch shortly.") : /*#__PURE__*/React.createElement("form", {
    onSubmit: e => {
      e.preventDefault();
      if (email.trim()) setSent(true);
    },
    style: {
      display: "flex",
      gap: 12,
      maxWidth: 460,
      margin: "0 auto",
      alignItems: "stretch"
    }
  }, /*#__PURE__*/React.createElement("div", {
    style: {
      flex: 1
    }
  }, /*#__PURE__*/React.createElement(Input, {
    placeholder: "Work email",
    type: "email",
    value: email,
    onChange: e => setEmail(e.target.value)
  })), /*#__PURE__*/React.createElement(Button, {
    type: "submit",
    variant: "primary",
    icon: /*#__PURE__*/React.createElement(Icon, {
      name: "arrow-right",
      size: 16
    })
  }, "Request Call"))));
}
Object.assign(window, {
  CTA
});
})(); } catch (e) { __ds_ns.__errors.push({ path: "ui_kits/website/CTA.jsx", error: String((e && e.message) || e) }); }

// ui_kits/website/Footer.jsx
try { (() => {
/* global React */
function Footer() {
  const {
    SignalMark,
    Wordmark
  } = window;
  return /*#__PURE__*/React.createElement("footer", {
    style: {
      background: "var(--surface-default)",
      borderTop: "1px solid var(--border-default)",
      padding: "48px 0"
    }
  }, /*#__PURE__*/React.createElement("div", {
    style: {
      maxWidth: "var(--container-max)",
      margin: "0 auto",
      padding: "0 32px",
      display: "flex",
      justifyContent: "space-between",
      alignItems: "center",
      flexWrap: "wrap",
      gap: 20
    }
  }, /*#__PURE__*/React.createElement("div", {
    style: {
      display: "flex",
      alignItems: "flex-end",
      gap: 10
    }
  }, /*#__PURE__*/React.createElement(Wordmark, {
    size: 14
  }), /*#__PURE__*/React.createElement(SignalMark, {
    size: 24
  })), /*#__PURE__*/React.createElement("div", {
    style: {
      fontSize: 12,
      color: "var(--text-muted)",
      fontFamily: "var(--font-mono)",
      letterSpacing: "0.04em"
    }
  }, "\xA9 2026 Bespoke Agentics. Intelligent by Design.")));
}
Object.assign(window, {
  Footer
});
})(); } catch (e) { __ds_ns.__errors.push({ path: "ui_kits/website/Footer.jsx", error: String((e && e.message) || e) }); }

// ui_kits/website/Hero.jsx
try { (() => {
/* global React */
const {
  Button,
  Pill,
  StatCard,
  Icon
} = window.BespokeAgenticsDesignSystem_167e29;
function Hero() {
  return /*#__PURE__*/React.createElement("div", {
    style: {
      padding: "140px 0 100px",
      textAlign: "center",
      position: "relative",
      overflow: "hidden"
    }
  }, /*#__PURE__*/React.createElement("div", {
    style: {
      position: "absolute",
      inset: 0,
      background: "var(--hero-gradient)",
      pointerEvents: "none"
    }
  }), /*#__PURE__*/React.createElement("img", {
    src: "../../assets/backgrounds/hero-bg-arcs.svg",
    alt: "",
    "aria-hidden": "true",
    style: {
      position: "absolute",
      bottom: -80,
      right: -40,
      width: 500,
      opacity: 0.5,
      pointerEvents: "none"
    }
  }), /*#__PURE__*/React.createElement("div", {
    style: {
      position: "relative",
      zIndex: 1,
      maxWidth: "var(--container-max)",
      margin: "0 auto",
      padding: "0 32px"
    }
  }, /*#__PURE__*/React.createElement("div", {
    style: {
      marginBottom: 32,
      display: "flex",
      justifyContent: "center"
    }
  }, /*#__PURE__*/React.createElement(Pill, {
    status: "success",
    pulse: true
  }, "Now deploying autonomous agents")), /*#__PURE__*/React.createElement("h1", {
    style: {
      fontSize: "clamp(40px, 6vw, 72px)",
      fontWeight: 800,
      color: "var(--text-heading)",
      lineHeight: 1.05,
      letterSpacing: "-0.03em",
      margin: "0 auto 24px",
      maxWidth: 900
    }
  }, "We build ", /*#__PURE__*/React.createElement("span", {
    style: {
      color: "var(--accent)"
    }
  }, "intelligent agents"), " that run your business"), /*#__PURE__*/React.createElement("p", {
    style: {
      fontSize: "clamp(16px, 2vw, 19px)",
      color: "var(--text-secondary)",
      maxWidth: 640,
      margin: "0 auto 40px",
      lineHeight: 1.7,
      fontWeight: 300
    }
  }, "Bespoke Agentics designs and deploys custom autonomous AI systems for enterprise, insurance, and e-commerce \u2014 purpose-built for the workflows that matter most to your bottom line."), /*#__PURE__*/React.createElement("div", {
    style: {
      display: "flex",
      gap: 16,
      justifyContent: "center",
      flexWrap: "wrap",
      marginBottom: 64
    }
  }, /*#__PURE__*/React.createElement(Button, {
    variant: "primary",
    icon: /*#__PURE__*/React.createElement(Icon, {
      name: "arrow-right",
      size: 16
    })
  }, "Schedule a Discovery Call"), /*#__PURE__*/React.createElement(Button, {
    variant: "secondary"
  }, "Explore Solutions")), /*#__PURE__*/React.createElement("div", {
    style: {
      display: "flex",
      justifyContent: "center",
      gap: 48,
      flexWrap: "wrap"
    }
  }, /*#__PURE__*/React.createElement(StatCard, {
    value: "87%",
    label: "Avg. task automation"
  }), /*#__PURE__*/React.createElement(StatCard, {
    value: "14x",
    label: "Faster processing"
  }), /*#__PURE__*/React.createElement(StatCard, {
    value: "$2.4M",
    label: "Avg. annual savings"
  }))));
}
Object.assign(window, {
  Hero
});
})(); } catch (e) { __ds_ns.__errors.push({ path: "ui_kits/website/Hero.jsx", error: String((e && e.message) || e) }); }

// ui_kits/website/Nav.jsx
try { (() => {
/* global React */
const {
  Button,
  Icon
} = window.BespokeAgenticsDesignSystem_167e29;
function SignalMark({
  size = 34
}) {
  return /*#__PURE__*/React.createElement("svg", {
    width: size,
    height: size,
    viewBox: "0 0 56 56",
    fill: "none",
    style: {
      display: "block"
    }
  }, /*#__PURE__*/React.createElement("circle", {
    cx: "7",
    cy: "51",
    r: "5.5",
    fill: "var(--logo-mark)"
  }), /*#__PURE__*/React.createElement("path", {
    d: "M 7 35 A 16 16 0 0 1 23 51",
    stroke: "var(--logo-mark)",
    strokeWidth: "2.5",
    fill: "none",
    strokeLinecap: "round",
    opacity: "0.85"
  }), /*#__PURE__*/React.createElement("path", {
    d: "M 7 23 A 28 28 0 0 1 35 51",
    stroke: "var(--logo-mark)",
    strokeWidth: "1.8",
    fill: "none",
    strokeLinecap: "round",
    opacity: "0.5"
  }), /*#__PURE__*/React.createElement("path", {
    d: "M 7 9 A 42 42 0 0 1 49 51",
    stroke: "var(--logo-mark)",
    strokeWidth: "1.2",
    fill: "none",
    strokeLinecap: "round",
    opacity: "0.25"
  }));
}
function Wordmark({
  size = 16
}) {
  return /*#__PURE__*/React.createElement("div", {
    style: {
      display: "flex",
      flexDirection: "column",
      alignItems: "flex-start",
      lineHeight: 1.1
    }
  }, /*#__PURE__*/React.createElement("span", {
    style: {
      fontWeight: 800,
      fontSize: size,
      color: "var(--logo-bespoke)",
      letterSpacing: "-0.02em"
    }
  }, "Bespoke"), /*#__PURE__*/React.createElement("span", {
    style: {
      fontWeight: 400,
      fontSize: size,
      color: "var(--logo-agentics)",
      letterSpacing: "-0.02em"
    }
  }, "Agentics"));
}
function Nav({
  theme,
  onToggle
}) {
  return /*#__PURE__*/React.createElement("nav", {
    style: {
      position: "sticky",
      top: 0,
      zIndex: 100,
      background: "var(--surface-overlay)",
      backdropFilter: "blur(20px)",
      WebkitBackdropFilter: "blur(20px)",
      borderBottom: "1px solid var(--border-default)"
    }
  }, /*#__PURE__*/React.createElement("div", {
    style: {
      maxWidth: "var(--container-max)",
      margin: "0 auto",
      padding: "0 32px",
      height: 64,
      display: "flex",
      alignItems: "center",
      justifyContent: "space-between"
    }
  }, /*#__PURE__*/React.createElement("div", {
    style: {
      display: "flex",
      alignItems: "flex-end",
      gap: 10
    }
  }, /*#__PURE__*/React.createElement(Wordmark, null), /*#__PURE__*/React.createElement(SignalMark, null)), /*#__PURE__*/React.createElement("div", {
    style: {
      display: "flex",
      alignItems: "center",
      gap: 32
    }
  }, ["Solutions", "Process", "Results"].map(l => /*#__PURE__*/React.createElement("a", {
    key: l,
    href: "#" + l.toLowerCase(),
    style: {
      fontSize: 14,
      color: "var(--text-secondary)",
      textDecoration: "none"
    }
  }, l)), /*#__PURE__*/React.createElement("button", {
    onClick: onToggle,
    title: "Toggle theme",
    style: {
      width: 36,
      height: 36,
      borderRadius: "var(--radius-full)",
      border: "1px solid var(--border-default)",
      background: "var(--surface-default)",
      color: "var(--text-secondary)",
      cursor: "pointer",
      display: "flex",
      alignItems: "center",
      justifyContent: "center"
    }
  }, /*#__PURE__*/React.createElement(Icon, {
    name: theme === "dark" ? "moon" : "sun",
    size: 16
  })), /*#__PURE__*/React.createElement(Button, {
    variant: "primary",
    size: "sm"
  }, "Get Started"))));
}
Object.assign(window, {
  Nav,
  SignalMark,
  Wordmark
});
})(); } catch (e) { __ds_ns.__errors.push({ path: "ui_kits/website/Nav.jsx", error: String((e && e.message) || e) }); }

// ui_kits/website/Process.jsx
try { (() => {
/* global React */
const PROCESS = [{
  n: "01",
  t: "Discovery & Mapping",
  p: "We embed with your team to map workflows, identify high-value automation opportunities, and quantify the ROI of each potential agent deployment."
}, {
  n: "02",
  t: "Architecture & Design",
  p: "Custom agent architectures designed around your data, systems, and compliance requirements. Every decision chain is transparent and auditable."
}, {
  n: "03",
  t: "Build & Train",
  p: "Agents are built on best-in-class foundation models, fine-tuned on your domain data, and rigorously tested against real-world edge cases."
}, {
  n: "04",
  t: "Deploy & Evolve",
  p: "Continuous monitoring, performance analytics, and iterative improvement. Your agents get smarter as they encounter new scenarios."
}];
function Process() {
  const {
    SectionHead
  } = window;
  return /*#__PURE__*/React.createElement("div", {
    id: "process",
    style: {
      padding: "100px 0",
      borderTop: "1px solid var(--border-default)"
    }
  }, /*#__PURE__*/React.createElement("div", {
    style: {
      maxWidth: "var(--container-max)",
      margin: "0 auto",
      padding: "0 32px"
    }
  }, /*#__PURE__*/React.createElement(SectionHead, {
    label: "How We Work",
    title: "From Discovery to Deployment",
    desc: "We don't sell off-the-shelf bots. Every engagement starts with understanding your operations deeply, then designing agents that scale with your business."
  }), /*#__PURE__*/React.createElement("div", {
    style: {
      display: "grid",
      gridTemplateColumns: "repeat(4, 1fr)",
      gap: 20
    }
  }, PROCESS.map(s => /*#__PURE__*/React.createElement("div", {
    key: s.n,
    style: {
      padding: "32px 24px",
      border: "1px solid var(--border-default)",
      borderRadius: "var(--radius-lg)"
    }
  }, /*#__PURE__*/React.createElement("div", {
    style: {
      fontFamily: "var(--font-mono)",
      fontSize: 12,
      color: "var(--accent)",
      letterSpacing: "0.06em",
      marginBottom: 16,
      opacity: 0.8
    }
  }, s.n), /*#__PURE__*/React.createElement("h4", {
    style: {
      fontSize: 17,
      fontWeight: 700,
      color: "var(--text-heading)",
      margin: "0 0 8px",
      letterSpacing: "-0.01em"
    }
  }, s.t), /*#__PURE__*/React.createElement("p", {
    style: {
      fontSize: 13.5,
      color: "var(--text-secondary)",
      lineHeight: 1.6,
      margin: 0
    }
  }, s.p))))));
}
Object.assign(window, {
  Process
});
})(); } catch (e) { __ds_ns.__errors.push({ path: "ui_kits/website/Process.jsx", error: String((e && e.message) || e) }); }

// ui_kits/website/Results.jsx
try { (() => {
/* global React */
const {
  Tag,
  Icon
} = window.BespokeAgenticsDesignSystem_167e29;
const CASES = [{
  tag: "Enterprise",
  t: "Automated Vendor Onboarding",
  p: "An agent that processes vendor applications, validates compliance docs, runs background checks through integrated APIs, and generates onboarding packages — reducing a 3-week process to 48 hours.",
  m: "92% reduction in onboarding time"
}, {
  tag: "Insurance",
  t: "Claims Processing Copilot",
  p: "A multi-modal agent that ingests claim submissions, extracts damage information from photos and adjuster notes, cross-references policy terms, and generates settlement recommendations.",
  m: "3.2x faster claim resolution"
}, {
  tag: "E-Commerce",
  t: "Dynamic Merchandising Engine",
  p: "An agent that continuously analyzes conversion data, customer segments, and inventory levels to autonomously adjust product placement, pricing, and promotion across 12,000+ SKUs.",
  m: "23% increase in revenue per visitor"
}, {
  tag: "Insurance",
  t: "Regulatory Compliance Monitor",
  p: "An always-on agent that tracks regulatory changes across 50 state jurisdictions, maps policy language against new requirements, and drafts amendment recommendations.",
  m: "100% regulatory coverage, zero missed deadlines"
}];
function Results() {
  const {
    SectionHead
  } = window;
  return /*#__PURE__*/React.createElement("div", {
    id: "results",
    style: {
      padding: "100px 0",
      borderTop: "1px solid var(--border-default)"
    }
  }, /*#__PURE__*/React.createElement("div", {
    style: {
      maxWidth: "var(--container-max)",
      margin: "0 auto",
      padding: "0 32px"
    }
  }, /*#__PURE__*/React.createElement(SectionHead, {
    label: "Real Results",
    title: "What Our Agents Deliver",
    desc: "Across industries, our agents are handling real workloads and delivering measurable impact from week one."
  }), /*#__PURE__*/React.createElement("div", {
    style: {
      display: "grid",
      gridTemplateColumns: "1fr 1fr",
      gap: 20
    }
  }, CASES.map(c => /*#__PURE__*/React.createElement("div", {
    key: c.t,
    style: {
      padding: "32px 28px",
      background: "var(--surface-default)",
      border: "1px solid var(--border-default)",
      borderRadius: "var(--radius-lg)"
    }
  }, /*#__PURE__*/React.createElement("div", {
    style: {
      marginBottom: 16
    }
  }, /*#__PURE__*/React.createElement(Tag, null, c.tag)), /*#__PURE__*/React.createElement("h4", {
    style: {
      fontSize: 16,
      fontWeight: 600,
      color: "var(--text-heading)",
      margin: "0 0 8px"
    }
  }, c.t), /*#__PURE__*/React.createElement("p", {
    style: {
      fontSize: 14,
      color: "var(--text-secondary)",
      lineHeight: 1.65,
      margin: 0
    }
  }, c.p), /*#__PURE__*/React.createElement("div", {
    style: {
      display: "inline-flex",
      alignItems: "center",
      gap: 6,
      marginTop: 16,
      fontFamily: "var(--font-mono)",
      fontSize: 12,
      color: "var(--success)"
    }
  }, /*#__PURE__*/React.createElement(Icon, {
    name: "arrow-up",
    size: 14,
    color: "var(--success)"
  }), c.m))))));
}
function TechStrip() {
  const logos = ["Claude", "GPT-4o", "LangGraph", "AWS", "Pinecone", "Temporal", "PostgreSQL"];
  return /*#__PURE__*/React.createElement("div", {
    style: {
      padding: "60px 0",
      borderTop: "1px solid var(--border-default)",
      textAlign: "center"
    }
  }, /*#__PURE__*/React.createElement("div", {
    style: {
      maxWidth: "var(--container-max)",
      margin: "0 auto",
      padding: "0 32px"
    }
  }, /*#__PURE__*/React.createElement("p", {
    style: {
      fontFamily: "var(--font-mono)",
      fontSize: 11,
      color: "var(--text-muted)",
      letterSpacing: "0.1em",
      textTransform: "uppercase",
      marginBottom: 24
    }
  }, "Built with best-in-class infrastructure"), /*#__PURE__*/React.createElement("div", {
    style: {
      display: "flex",
      justifyContent: "center",
      gap: 20,
      flexWrap: "wrap"
    }
  }, logos.map(l => /*#__PURE__*/React.createElement("span", {
    key: l,
    style: {
      fontFamily: "var(--font-mono)",
      fontSize: 14,
      color: "var(--text-muted)",
      padding: "8px 16px",
      border: "1px solid var(--border-subtle)",
      borderRadius: "var(--radius-sm)",
      opacity: 0.7
    }
  }, l)))));
}
Object.assign(window, {
  Results,
  TechStrip
});
})(); } catch (e) { __ds_ns.__errors.push({ path: "ui_kits/website/Results.jsx", error: String((e && e.message) || e) }); }

// ui_kits/website/Solutions.jsx
try { (() => {
/* global React */
const {
  Icon
} = window.BespokeAgenticsDesignSystem_167e29;
const VERTICALS = [{
  icon: "enterprise",
  title: "Enterprise Operations",
  desc: "Autonomous agents that orchestrate cross-functional workflows, from procurement cycles to compliance reporting — replacing manual handoffs with intelligent decision chains.",
  caps: ["Multi-system data reconciliation across ERP, CRM, and BI platforms in real time", "Intelligent document routing that reads, classifies, and routes contracts", "Automated compliance monitoring with natural-language audit trails", "Meeting-to-action agents that convert discussions into tracked deliverables"]
}, {
  icon: "insurance",
  title: "Insurance Intelligence",
  desc: "Purpose-built agents for the insurance lifecycle — underwriting, claims, and policyholder engagement — trained on industry logic and regulatory frameworks.",
  caps: ["Claims triage agents that assess severity and extract damage details from photos", "Underwriting copilots that synthesize risk profiles and medical records", "Policy renewal agents that identify churn risk and generate retention offers", "Fraud detection that cross-references claim patterns and behavioral signals"]
}, {
  icon: "ecommerce",
  title: "E-Commerce Automation",
  desc: "Revenue-driving agents that optimize every stage of the customer journey — from discovery to post-purchase — adapting in real time to buyer signals.",
  caps: ["Dynamic pricing agents that analyze competitor data and demand curves hourly", "Customer support agents that resolve issues, process returns, and upsell", "Catalog enrichment that generates descriptions and SEO metadata at scale", "Inventory intelligence that predicts stockouts and automates reorders"]
}];
function VerticalCard({
  v
}) {
  const [hover, setHover] = React.useState(false);
  return /*#__PURE__*/React.createElement("div", {
    onMouseEnter: () => setHover(true),
    onMouseLeave: () => setHover(false),
    style: {
      border: "1px solid " + (hover ? "var(--blue-900)" : "var(--border-default)"),
      borderRadius: "var(--radius-lg)",
      overflow: "hidden",
      display: "flex",
      flexDirection: "column",
      boxShadow: hover ? "var(--shadow-glow)" : "none",
      transform: hover ? "translateY(-2px)" : "none",
      transition: "all 0.3s var(--ease-standard)"
    }
  }, /*#__PURE__*/React.createElement("div", {
    style: {
      padding: "40px 28px 28px"
    }
  }, /*#__PURE__*/React.createElement("div", {
    style: {
      width: 48,
      height: 48,
      background: "var(--interactive-subtle)",
      border: "1px solid var(--border-accent)",
      borderRadius: "var(--radius-md)",
      display: "flex",
      alignItems: "center",
      justifyContent: "center",
      marginBottom: 20
    }
  }, /*#__PURE__*/React.createElement(Icon, {
    name: v.icon,
    size: 24,
    color: "var(--accent)"
  })), /*#__PURE__*/React.createElement("h3", {
    style: {
      fontSize: 22,
      fontWeight: 700,
      color: "var(--text-heading)",
      letterSpacing: "-0.01em",
      margin: "0 0 8px"
    }
  }, v.title), /*#__PURE__*/React.createElement("p", {
    style: {
      fontSize: 14,
      color: "var(--text-secondary)",
      lineHeight: 1.65,
      margin: 0
    }
  }, v.desc)), /*#__PURE__*/React.createElement("div", {
    style: {
      padding: "0 28px 28px",
      flex: 1
    }
  }, v.caps.map((c, i) => /*#__PURE__*/React.createElement("div", {
    key: i,
    style: {
      display: "flex",
      gap: 10,
      padding: "10px 0",
      borderTop: i === 0 ? "none" : "1px solid var(--border-subtle)"
    }
  }, /*#__PURE__*/React.createElement("span", {
    style: {
      width: 5,
      height: 5,
      borderRadius: "50%",
      background: "var(--accent)",
      marginTop: 7,
      flexShrink: 0,
      opacity: 0.7
    }
  }), /*#__PURE__*/React.createElement("span", {
    style: {
      fontSize: 13,
      color: "var(--text-secondary)",
      lineHeight: 1.55
    }
  }, c)))));
}
function SectionHead({
  label,
  title,
  desc
}) {
  return /*#__PURE__*/React.createElement(React.Fragment, null, /*#__PURE__*/React.createElement("div", {
    style: {
      fontFamily: "var(--font-mono)",
      fontSize: 11,
      color: "var(--accent)",
      letterSpacing: "0.12em",
      textTransform: "uppercase",
      marginBottom: 12
    }
  }, label), /*#__PURE__*/React.createElement("h2", {
    style: {
      fontSize: "clamp(32px, 4vw, 44px)",
      fontWeight: 800,
      color: "var(--text-heading)",
      letterSpacing: "-0.02em",
      lineHeight: 1.1,
      margin: "0 0 16px"
    }
  }, title), desc && /*#__PURE__*/React.createElement("p", {
    style: {
      fontSize: 17,
      color: "var(--text-secondary)",
      maxWidth: 640,
      lineHeight: 1.7,
      margin: "0 0 48px",
      fontWeight: 300
    }
  }, desc));
}
function Solutions() {
  return /*#__PURE__*/React.createElement("div", {
    id: "solutions",
    style: {
      padding: "100px 0",
      borderTop: "1px solid var(--border-default)"
    }
  }, /*#__PURE__*/React.createElement("div", {
    style: {
      maxWidth: "var(--container-max)",
      margin: "0 auto",
      padding: "0 32px"
    }
  }, /*#__PURE__*/React.createElement(SectionHead, {
    label: "What We Build",
    title: "Agentic Solutions, Tailored to Your Industry",
    desc: "Every business has workflows too complex for simple rules, yet too repetitive to waste human expertise on. That's where our agents live."
  }), /*#__PURE__*/React.createElement("div", {
    style: {
      display: "grid",
      gridTemplateColumns: "1fr 1fr 1fr",
      gap: 20
    }
  }, VERTICALS.map(v => /*#__PURE__*/React.createElement(VerticalCard, {
    key: v.title,
    v: v
  })))));
}
Object.assign(window, {
  Solutions,
  SectionHead
});
})(); } catch (e) { __ds_ns.__errors.push({ path: "ui_kits/website/Solutions.jsx", error: String((e && e.message) || e) }); }

// ui_kits/website/app.jsx
try { (() => {
/* global React, ReactDOM */
function App() {
  const [theme, setTheme] = React.useState("dark");
  React.useEffect(() => {
    document.documentElement.setAttribute("data-theme", theme);
  }, [theme]);
  const {
    Nav,
    Hero,
    Solutions,
    Process,
    Results,
    TechStrip,
    CTA,
    Footer
  } = window;
  return /*#__PURE__*/React.createElement("div", {
    style: {
      background: "var(--surface-page)",
      color: "var(--text-primary)",
      minHeight: "100vh",
      fontFamily: "var(--font-body)",
      transition: "background 0.3s, color 0.3s"
    }
  }, /*#__PURE__*/React.createElement(Nav, {
    theme: theme,
    onToggle: () => setTheme(t => t === "dark" ? "light" : "dark")
  }), /*#__PURE__*/React.createElement(Hero, null), /*#__PURE__*/React.createElement(Solutions, null), /*#__PURE__*/React.createElement(Process, null), /*#__PURE__*/React.createElement(Results, null), /*#__PURE__*/React.createElement(TechStrip, null), /*#__PURE__*/React.createElement(CTA, null), /*#__PURE__*/React.createElement(Footer, null));
}
ReactDOM.createRoot(document.getElementById("root")).render(/*#__PURE__*/React.createElement(App, null));
})(); } catch (e) { __ds_ns.__errors.push({ path: "ui_kits/website/app.jsx", error: String((e && e.message) || e) }); }

__ds_ns.Button = __ds_scope.Button;

__ds_ns.Card = __ds_scope.Card;

__ds_ns.Icon = __ds_scope.Icon;

__ds_ns.StatCard = __ds_scope.StatCard;

__ds_ns.Tag = __ds_scope.Tag;

__ds_ns.Badge = __ds_scope.Badge;

__ds_ns.Pill = __ds_scope.Pill;

__ds_ns.Input = __ds_scope.Input;

})();
