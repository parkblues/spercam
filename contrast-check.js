// contrast-check.js
// Recomputes the WCAG contrast ratios quoted in DESIGN.md.
// Standalone file: index.html never loads it. Run in a browser console or with node.

const THEMES = {
  light: {
    canvas: "#f2f2f7",
    card: "#ffffff",
    label: "#1c1c1e",
    labelSecondary: "#636366",
    accentFill: "#0071e3",
    accentText: "#0066cc",
    destructive: "#d70015",
  },
  dark: {
    canvas: "#000000",
    card: "#1c1c1e",
    label: "#ffffff",
    labelSecondary: "#9d9da3",
    accentFill: "#0071e3",
    accentText: "#4aa3ff",
    destructive: "#ff6961",
  },
};

const PAIRS = [
  ["label", "card", 4.5],
  ["label", "canvas", 4.5],
  ["labelSecondary", "canvas", 4.5],
  ["labelSecondary", "card", 4.5],
  ["accentText", "canvas", 4.5],
  ["accentText", "card", 4.5],
  ["white", "accentFill", 4.5],
  ["destructive", "card", 4.5],
];

const hexToRgb = (hex) => {
  const value = hex.replace("#", "");
  return [0, 2, 4].map((index) => parseInt(value.slice(index, index + 2), 16) / 255);
};

const linearize = (channel) =>
  channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;

const luminance = (hex) => {
  const [red, green, blue] = hexToRgb(hex).map(linearize);
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
};

const ratio = (foreground, background) => {
  const first = luminance(foreground);
  const second = luminance(background);
  return (Math.max(first, second) + 0.05) / (Math.min(first, second) + 0.05);
};

const report = Object.entries(THEMES).map(([theme, tokens]) => {
  const palette = { ...tokens, white: "#ffffff" };
  return {
    theme,
    pairs: PAIRS.map(([foreground, background, minimum]) => {
      const value = ratio(palette[foreground], palette[background]);
      return {
        foreground,
        background,
        value: Number(value.toFixed(2)),
        minimum,
        pass: value >= minimum,
      };
    }),
  };
});

if (typeof document === "undefined") {
  for (const { theme, pairs } of report) {
    console.log(theme);
    for (const pair of pairs) {
      console.log(
        `  ${pair.foreground} on ${pair.background}: ${pair.value}:1 ${pair.pass ? "pass" : "FAIL"}`,
      );
    }
  }
}

if (typeof module !== "undefined" && module.exports) {
  module.exports = { ratio, report };
}
