// Key combinations (as in Tasqlet): as the global key is stored (`Ctrl+Alt+KeyD`, the names of
// KeyboardEvent.code, which the shell's parser reads) and as they are shown (`Strg+Alt+D`).

const MODIFIERS = ["Control", "Shift", "Alt", "Meta", "AltGraph", "OS", "Super", "Hyper"];

/** The combination a key press makes, or null while only modifiers are held. Without Ctrl, Alt or
 *  Super only F1 … F24 count: a plain letter as a global key would swallow it everywhere. */
export function comboFromEvent(
  e: Pick<KeyboardEvent, "key" | "code" | "ctrlKey" | "altKey" | "shiftKey" | "metaKey">,
): string | null {
  if (MODIFIERS.includes(e.key) || !e.code) return null;
  const mods = [e.ctrlKey && "Ctrl", e.altKey && "Alt", e.shiftKey && "Shift", e.metaKey && "Super"].filter(
    (m): m is string => !!m,
  );
  const fkey = /^F\d{1,2}$/.test(e.code);
  if (!fkey && !(e.ctrlKey || e.altKey || e.metaKey)) return null;
  return [...mods, e.code].join("+");
}

const NAMES: Record<string, string> = {
  Ctrl: "Strg",
  Shift: "Umschalt",
  Space: "Leertaste",
  ArrowUp: "↑",
  ArrowDown: "↓",
  ArrowLeft: "←",
  ArrowRight: "→",
};

/** A combination for the eye: `Ctrl+Alt+KeyD` → `Strg+Alt+D`. */
export function keyLabel(combo: string): string {
  return combo
    .split("+")
    .map((part) => NAMES[part] ?? /^(?:Key|Digit|Numpad)(.+)$/.exec(part)?.[1] ?? part)
    .join("+");
}
