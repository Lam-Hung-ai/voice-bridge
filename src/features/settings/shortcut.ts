/** Phím theo vị trí trên bàn phím (`event.code`), để bộ gõ hay ngôn ngữ bàn phím không làm đổi tên phím. */
const NAMES: Readonly<Record<string, string>> = {
  Space: "Space",
  Tab: "Tab",
  Enter: "Enter",
  Backspace: "Backspace",
  Delete: "Delete",
  Insert: "Insert",
  Home: "Home",
  End: "End",
  PageUp: "PageUp",
  PageDown: "PageDown",
  Pause: "Pause",
  ScrollLock: "ScrollLock",
  ArrowUp: "Up",
  ArrowDown: "Down",
  ArrowLeft: "Left",
  ArrowRight: "Right",
};

const mainKey = (code: string) =>
  NAMES[code] ?? /^(?:Key([A-Z])|Digit([0-9])|(F[0-9]{1,2}))$/.exec(code)?.slice(1).find(Boolean);

/**
 * Viết tổ hợp đang bấm theo cách Rust đọc được, ví dụ `Ctrl+Alt+Space`. `null`: mới bấm phím bổ trợ, hoặc phím không có tên.
 * Dùng được làm phím nói hay không là do Rust quyết.
 */
export function shortcutOf(event: KeyboardEvent): string | null {
  const key = mainKey(event.code);
  if (!key) return null;
  const held = [
    event.ctrlKey && "Ctrl",
    event.altKey && "Alt",
    event.shiftKey && "Shift",
    event.metaKey && "Super",
  ];
  return [...held.filter(Boolean), key].join("+");
}
