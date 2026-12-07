import type { Hotkey } from "../../bindings";

const MODIFIERS = new Set(["Control", "Alt", "Shift", "Meta", "OS", "AltGraph", "CapsLock", "Fn"]);
const ARROWS: Record<string, string> = { ArrowUp: "Up", ArrowDown: "Down", ArrowLeft: "Left", ArrowRight: "Right" };
const SHOWN: Record<string, string> = { Up: "↑", Down: "↓", Left: "←", Right: "→" };
const META = navigator.userAgent.includes("Windows") ? "Win" : "Super";

export function fromEvent(event: KeyboardEvent): Hotkey | null {
  if (MODIFIERS.has(event.key)) return null;
  const key = keyName(event.code);
  if (!key) return null;
  return { ctrl: event.ctrlKey, alt: event.altKey, shift: event.shiftKey, meta: event.metaKey, key };
}

function keyName(code: string) {
  if (code.startsWith("Key")) return code.slice(3);
  if (code.startsWith("Digit")) return code.slice(5);
  return ARROWS[code] ?? code;
}

export function parts(hotkey: Hotkey) {
  return [
    hotkey.ctrl && "Ctrl",
    hotkey.alt && "Alt",
    hotkey.shift && "Shift",
    hotkey.meta && META,
    SHOWN[hotkey.key] ?? hotkey.key,
  ].filter((part): part is string => Boolean(part));
}

export function label(hotkey: Hotkey) {
  return parts(hotkey).join("+");
}

export function same(first: Hotkey, second: Hotkey) {
  return (
    first.key === second.key &&
    first.ctrl === second.ctrl &&
    first.alt === second.alt &&
    first.shift === second.shift &&
    first.meta === second.meta
  );
}
