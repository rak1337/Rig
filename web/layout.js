/* The keyboard: key sizes, positions and LED cells. Loaded before app.js by the console
   and before hid.js by the WebHID build. */

const U = 44;
const GAP = 6;
const STEP = U + GAP;

const k = (code, label, w = 1, shift = null) => ({ code, label, w, shift });
const gap = (w) => ({ gap: w });

const ROWS = [
  { keys: [k("Escape", "Esc"), gap(1),
    k("F1", "F1"), k("F2", "F2"), k("F3", "F3"), k("F4", "F4"), gap(0.5),
    k("F5", "F5"), k("F6", "F6"), k("F7", "F7"), k("F8", "F8"), gap(0.5),
    k("F9", "F9"), k("F10", "F10"), k("F11", "F11"), k("F12", "F12"), gap(0.5),
    k("PrintScreen", "PrtSc"), k("ScrollLock", "ScrLk"), k("Pause", "Pause")] },
  { keys: [k("Backquote", "`", 1, "~"), k("Digit1", "1", 1, "!"), k("Digit2", "2", 1, "@"),
    k("Digit3", "3", 1, "#"), k("Digit4", "4", 1, "$"), k("Digit5", "5", 1, "%"),
    k("Digit6", "6", 1, "^"), k("Digit7", "7", 1, "&"), k("Digit8", "8", 1, "*"),
    k("Digit9", "9", 1, "("), k("Digit0", "0", 1, ")"), k("Minus", "-", 1, "_"),
    k("Equal", "=", 1, "+"), k("Backspace", "Backspace", 2)] },
  { keys: [k("Tab", "Tab", 1.5), k("KeyQ", "Q"), k("KeyW", "W"), k("KeyE", "E"),
    k("KeyR", "R"), k("KeyT", "T"), k("KeyY", "Y"), k("KeyU", "U"), k("KeyI", "I"),
    k("KeyO", "O"), k("KeyP", "P"), k("BracketLeft", "["), k("BracketRight", "]"),
    k("Backslash", "\\", 1.5)] },
  { keys: [k("CapsLock", "Caps", 1.75), k("KeyA", "A"), k("KeyS", "S"), k("KeyD", "D"),
    k("KeyF", "F"), k("KeyG", "G"), k("KeyH", "H"), k("KeyJ", "J"), k("KeyK", "K"),
    k("KeyL", "L"), k("Semicolon", ";"), k("Quote", "'"), k("Enter", "Return", 2.25)] },
  { keys: [k("ShiftLeft", "Shift", 2.25), k("KeyZ", "Z"), k("KeyX", "X"), k("KeyC", "C"),
    k("KeyV", "V"), k("KeyB", "B"), k("KeyN", "N"), k("KeyM", "M"), k("Comma", ","),
    k("Period", "."), k("Slash", "/"), k("ShiftRight", "Shift", 2.75)] },
  { keys: [k("ControlLeft", "Ctrl", 1.25), k("MetaLeft", "Cmd", 1.25), k("AltLeft", "Opt", 1.25),
    k("Space", "", 6.25), k("AltRight", "Opt", 1.25), k("FnKey", "Fn", 1.25),
    k("ContextMenu", "Menu", 1.25), k("ControlRight", "Ctrl", 1.25)] },
];

const NAV = [
  { code: "Insert", label: "Ins", r: 1, c: 15.5 },
  { code: "Home", label: "Home", r: 1, c: 16.5 },
  { code: "PageUp", label: "PgUp", r: 1, c: 17.5 },
  { code: "Delete", label: "Del", r: 2, c: 15.5 },
  { code: "End", label: "End", r: 2, c: 16.5 },
  { code: "PageDown", label: "PgDn", r: 2, c: 17.5 },
  { code: "ArrowUp", label: "↑", r: 4, c: 16.5 },
  { code: "ArrowLeft", label: "←", r: 5, c: 15.5 },
  { code: "ArrowDown", label: "↓", r: 5, c: 16.5 },
  { code: "ArrowRight", label: "→", r: 5, c: 17.5 },
];

/* Physical key -> LED cell (row, column). From OpenRGB's BlackWidow Chroma TE
   layout, cross-checked against Razer's Chroma SDK RZKEY grid (0xRRCC). */
const KEY_CELLS = {
  Escape: [0, 1],
  F1: [0, 3], F2: [0, 4], F3: [0, 5], F4: [0, 6],
  F5: [0, 7], F6: [0, 8], F7: [0, 9], F8: [0, 10],
  F9: [0, 11], F10: [0, 12], F11: [0, 13], F12: [0, 14],
  PrintScreen: [0, 15], ScrollLock: [0, 16], Pause: [0, 17],
  Backquote: [1, 1],
  Digit1: [1, 2], Digit2: [1, 3], Digit3: [1, 4], Digit4: [1, 5],
  Digit5: [1, 6], Digit6: [1, 7], Digit7: [1, 8], Digit8: [1, 9],
  Digit9: [1, 10], Digit0: [1, 11], Minus: [1, 12], Equal: [1, 13],
  Backspace: [1, 14], Insert: [1, 15], Home: [1, 16], PageUp: [1, 17],
  Tab: [2, 1],
  KeyQ: [2, 2], KeyW: [2, 3], KeyE: [2, 4], KeyR: [2, 5],
  KeyT: [2, 6], KeyY: [2, 7], KeyU: [2, 8], KeyI: [2, 9],
  KeyO: [2, 10], KeyP: [2, 11], BracketLeft: [2, 12], BracketRight: [2, 13],
  Backslash: [2, 14], Delete: [2, 15], End: [2, 16], PageDown: [2, 17],
  CapsLock: [3, 1],
  KeyA: [3, 2], KeyS: [3, 3], KeyD: [3, 4], KeyF: [3, 5],
  KeyG: [3, 6], KeyH: [3, 7], KeyJ: [3, 8], KeyK: [3, 9],
  KeyL: [3, 10], Semicolon: [3, 11], Quote: [3, 12], Enter: [3, 14],
  ShiftLeft: [4, 1],
  KeyZ: [4, 3], KeyX: [4, 4], KeyC: [4, 5], KeyV: [4, 6],
  KeyB: [4, 7], KeyN: [4, 8], KeyM: [4, 9], Comma: [4, 10],
  Period: [4, 11], Slash: [4, 12], ShiftRight: [4, 14], ArrowUp: [4, 16],
  ControlLeft: [5, 1], MetaLeft: [5, 2], AltLeft: [5, 3], Space: [5, 7],
  AltRight: [5, 11], FnKey: [5, 12], ContextMenu: [5, 13], ControlRight: [5, 14],
  ArrowLeft: [5, 15], ArrowDown: [5, 16], ArrowRight: [5, 17],
};
