// The phone's colours: the kit's "auto" pair, Sonne (light) and Venus (dark), as Compose colours. The
// desktop takes them from the kit's sx.css directly. Checks Daylet's own rules (the sun bar) on top of
// the kit's and writes
//   ../android/app/src/main/java/run/bespex/daylet/Palette.gen.kt
// Run it after updating @bespex/themes.
//
//   node tools/themes.mjs        check and write
//   node tools/themes.mjs -v     every rule with its value

import { writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { AUTO, THEMES, check, contrast, derive, mix } from "@bespex/themes";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const verbose = process.argv.includes("-v");
const themes = [AUTO.light, AUTO.dark].map((id) => THEMES.find((t) => t.id === id));

/** Daylet's own colours, derived from the roles like in app.css: the cool grey of shadow and the
 *  darker blocks of appointments in the sun bar. */
function daylet(r) {
  const shadow = mix(r["ink-3"], "#7d8ba0", 0.45);
  const busy = r.scheme === "dark" ? mix(r.accent, r.bg, 0.55) : mix(r.accent, r.ink, 0.42);
  return { shadow, busy };
}

/** The light of the three parts of a day (zoom level T), by hand, for both apps. The evening is a night
 *  sky in both schemes. */
const PHASES = {
  morning: {
    light: { bandTop: "#ffe6b8", bandMid: "#f9d198", bandBottom: "#fbe4bc", canvas: "#faf3e6", card: "#fffdf8", cardBorder: "#edd8b4", accent: "#cc6f00", accentSoft: "#fde8be", ink: "#332619", ink2: "#624f3c", ink3: "#836e59", glow: "#ee982247", darkChrome: false },
    dark: { bandTop: "#3a2718", bandMid: "#2b1f1b", bandBottom: "#1e1819", canvas: "#1c1718", card: "#282020", cardBorder: "#433227", accent: "#f4b64c", accentSoft: "#433018", ink: "#f0e4d2", ink2: "#c6b6a2", ink3: "#9c8d7c", glow: "#f4b64c38", darkChrome: false },
  },
  afternoon: {
    light: { bandTop: "#f6c278", bandMid: "#ee9f56", bandBottom: "#f5cca0", canvas: "#faf1e2", card: "#fffbf3", cardBorder: "#ebc79b", accent: "#b54e0b", accentSoft: "#fbe0ba", ink: "#352113", ink2: "#684630", ink3: "#8c664d", glow: "#e272224d", darkChrome: false },
    dark: { bandTop: "#442416", bandMid: "#2e1b18", bandBottom: "#1d1618", canvas: "#1c1618", card: "#291f20", cardBorder: "#4d2f22", accent: "#f39a42", accentSoft: "#482817", ink: "#f3e4d3", ink2: "#c9b09c", ink3: "#9e8472", glow: "#f39a4240", darkChrome: false },
  },
  evening: {
    light: { bandTop: "#141b30", bandMid: "#1e2640", bandBottom: "#232c4a", canvas: "#151b2c", card: "#212942", cardBorder: "#323c5c", accent: "#ecc46c", accentSoft: "#2e344e", ink: "#f2ead9", ink2: "#c0c4d4", ink3: "#8b93ae", glow: "#ecc46c38", darkChrome: true },
    dark: { bandTop: "#141b30", bandMid: "#1e2640", bandBottom: "#232c4a", canvas: "#151b2c", card: "#212942", cardBorder: "#323c5c", accent: "#ecc46c", accentSoft: "#2e344e", ink: "#f2ead9", ink2: "#c0c4d4", ink3: "#8b93ae", glow: "#ecc46c38", darkChrome: true },
  },
};

let broken = 0;
for (const t of themes) {
  const r = derive(t);
  const d = daylet(r);
  const own = [
    ["sun bar against bg", contrast(r.accent, r.bg), 2.5],
    ["sun bar against band (panel)", contrast(r.accent, r.panel), 2.5],
    ["appointment against sun", contrast(d.busy, r.accent), 1.8],
    ["shadow dot against panel", contrast(d.shadow, r.panel), 2.5],
  ].map(([rule, value, need]) => ({ rule, value, need, ok: value >= need, kind: "contrast", a: "", b: "" }));
  const findings = [...check(t), ...own];
  const fails = findings.filter((f) => !f.ok);
  broken += fails.length;
  console.log(`${fails.length ? "✗" : "✓"} ${t.name.de}: ${findings.length - fails.length} of ${findings.length} rules met; ink on bg ${contrast(r.ink, r.bg).toFixed(1)} : 1`);
  for (const f of verbose ? findings : fails) {
    const v = f.kind === "contrast" ? `${f.value.toFixed(2)} : 1, needs ${f.need}` : `apart ${f.value.toFixed(1)}, needs ${f.need}`;
    console.log(`    ${f.ok ? "ok  " : "FAIL"} ${f.rule.padEnd(52)} ${v}   ${f.a} ${f.b}`);
  }
}

// Phone: the roles the app uses, as Compose colours.
const hex = (c) => {
  const m = /^#([0-9a-f]{6})$/i.exec(c);
  if (!m) throw new Error(`not a plain colour: ${c}`);
  return `Color(0xFF${m[1].toUpperCase()})`;
};
const kotlin = (t) => {
  const r = derive(t);
  const d = daylet(r);
  const v = {
    bg: r.bg, panel: r.panel, raised: r.raised, field: r.field, line: r.line, lineStrong: r["line-strong"],
    hover: r.hover, ink: r.ink, ink2: r["ink-2"], ink3: r["ink-3"], accent: r.accent, accentInk: r["accent-ink"],
    accentSoft: r["accent-soft"], accentFill: r["accent-fill"], onAccent: r["on-accent"], shadow: d.shadow,
    busy: d.busy, toast: r.inv, onToast: r["on-inv"], toastAction: r["accent-inv"],
  };
  const args = Object.entries(v).map(([k, c]) => `    ${k} = ${hex(c)},`).join("\n");
  return `/** ${t.name.de} (${t.scheme}) */\nval ${t.id[0].toUpperCase() + t.id.slice(1)} = Palette(\n    dark = ${t.scheme === "dark"},\n${args}\n)\n`;
};
writeFileSync(
  join(root, "../android/app/src/main/java/run/bespex/daylet/Palette.gen.kt"),
  "// Generated by desktop/tools/themes.mjs from @bespex/themes. Do not edit.\n\npackage run.bespex.daylet\n\nimport androidx.compose.ui.graphics.Color\n\n" +
    themes.map(kotlin).join("\n"),
);
// The parts of the day, for both apps.
const argb = (c) => {
  const m = /^#([0-9a-f]{6})([0-9a-f]{2})?$/i.exec(c);
  if (!m) throw new Error(`not a colour: ${c}`);
  return `Color(0x${(m[2] ?? "ff").toUpperCase()}${m[1].toUpperCase()})`;
};
const compose = (v) => {
  const args = Object.entries(v).map(([k, c]) => `        ${k} = ${k === "darkChrome" ? c : argb(c)},`);
  return `PhaseColors(\n${args.join("\n")}\n    )`;
};
const name = (s) => s[0].toUpperCase() + s.slice(1);
writeFileSync(
  join(root, "../android/app/src/main/java/run/bespex/daylet/Phases.gen.kt"),
  "// Generated by desktop/tools/themes.mjs. Do not edit.\n\npackage run.bespex.daylet\n\nimport androidx.compose.ui.graphics.Color\n\n" +
    "fun Palette.phaseColors(phase: DayPhase): PhaseColors = when (phase) {\n" +
    Object.entries(PHASES)
      .map(([p, s]) => `    DayPhase.${name(p)} -> if (!dark) ${compose(s.light)} else ${compose(s.dark)}`)
      .join("\n") +
    "\n}\n",
);
const kebab = (k) => k.replace(/([A-Z]|\d)/g, "-$1").toLowerCase();
const css = (scope, scheme, indent) =>
  Object.entries(PHASES)
    .map(([p, s]) => {
      const lines = Object.entries(s[scheme])
        .filter(([k]) => k !== "darkChrome")
        .map(([k, c]) => `${indent}  --dl-ph-${kebab(k)}: ${c};`);
      return `${indent}${scope}[data-phase="${p}"] {\n${lines.join("\n")}\n${indent}}\n`;
    })
    .join("");
writeFileSync(
  join(root, "src/phases.gen.css"),
  "/* Generated by tools/themes.mjs. Do not edit. */\n" +
    css("", "light", "") +
    "@media (prefers-color-scheme: dark) {\n" +
    css('[data-sx-theme="auto"] ', "dark", "  ") +
    "}\n",
);
process.exit(broken ? 1 : 0);
