import { describe, expect, it } from "vitest";
import { comboFromEvent, keyLabel } from "./keys";

const press = (
  code: string,
  key: string,
  mods: Partial<Record<"ctrlKey" | "altKey" | "shiftKey" | "metaKey", boolean>> = {},
) => comboFromEvent({ code, key, ctrlKey: false, altKey: false, shiftKey: false, metaKey: false, ...mods });

describe("the global key", () => {
  it("is recorded as the shell reads it", () => {
    expect(press("KeyD", "d", { ctrlKey: true, altKey: true })).toBe("Ctrl+Alt+KeyD");
    expect(press("F9", "F9")).toBe("F9");
    expect(press("KeyD", "d")).toBeNull();
    expect(press("ShiftLeft", "Shift", { shiftKey: true })).toBeNull();
  });

  it("is shown in German", () => {
    expect(keyLabel("Ctrl+Alt+KeyD")).toBe("Strg+Alt+D");
    expect(keyLabel("Super+Shift+Digit1")).toBe("Super+Umschalt+1");
  });
});
