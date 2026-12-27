import { emit } from "@tauri-apps/api/event";
import { mockIPC } from "@tauri-apps/api/mocks";
import { act, fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { messages, MessagesContext } from "../../shared/i18n";
import type { EngineState } from "../../shared/ipc/engine-view";
import type { ErrorCode } from "../../shared/ipc/error-codes";
import { Settings } from "./index";
import type { Change, Preferences } from "../../shared/ipc/preferences";
import { usePreferences } from "../../shared/ipc/use-preferences";
import { shortcutOf } from "./shortcut";

const text = messages.vi;
const usual: Preferences = {
  language: "system",
  talkKey: "F9",
  keepHistory: "fourteenDays",
  sources: [{ site: "claude", browser: "chrome", profile: "Default" }],
  setUp: true,
  startAtLogin: false,
};
const idle: EngineState = {
  extension: "connected",
  sources: [],
  recording: null,
  processing: null,
  lastTurn: null,
  talkKey: { shortcut: "F9", status: { kind: "ready" } },
  history: null,
  overlay: { kind: "hidden" },
};

function Screen() {
  const { preferences, problem, change } = usePreferences();
  return preferences && <Settings {...{ preferences, problem, change }} />;
}

/** Rust giả: nhận thay đổi nào thì báo lại giá trị mới, hoặc từ chối với `refuse`. */
function show({ refuse, engine = idle }: { refuse?: ErrorCode; engine?: EngineState } = {}) {
  let current = usual;
  const changes: Change[] = [];
  mockIPC(
    async (command, args) => {
      if (command === "engine_view") return { kind: "running", state: engine };
      if (command === "preferences") return current;
      const { change } = args as { change: Change };
      changes.push(change);
      if (refuse) throw Object.assign(new Error("Rust từ chối"), { code: refuse });
      current = { ...current, [change.kind]: change.value };
      await emit("preferences", current);
      return null;
    },
    { shouldMockEvents: true },
  );
  render(
    <MessagesContext value={text}>
      <Screen />
    </MessagesContext>,
  );
  return changes;
}
const select = (name: string) => screen.findByRole("combobox", { name });

test("đổi ngôn ngữ và khởi động cùng máy", async () => {
  const user = userEvent.setup();
  const changes = show();
  await user.selectOptions(await select(text.settings.language), text.settings.languages.en);
  await user.click(screen.getByRole("checkbox", { name: text.settings.startAtLogin }));
  expect(changes).toEqual([
    { kind: "language", value: "en" },
    { kind: "startAtLogin", value: true },
  ]);
  expect(await select(text.settings.language)).toHaveValue("en");
  expect(screen.getByRole("checkbox")).toBeChecked();
});

test("đổi phím nói bằng cách bấm phím mới, Esc thì thôi", async () => {
  const user = userEvent.setup();
  const changes = show();
  await user.click(await screen.findByRole("button", { name: text.settings.change }));
  expect(screen.getByText(text.settings.pressKeys)).toBeVisible();
  fireEvent.keyDown(window, { code: "ControlLeft", ctrlKey: true }); // mới bấm phím bổ trợ
  expect(changes).toEqual([]);
  fireEvent.keyDown(window, { code: "Space", ctrlKey: true, altKey: true });
  expect(await screen.findByText("Ctrl+Alt+Space")).toBeVisible();

  await user.click(screen.getByRole("button", { name: text.settings.change }));
  fireEvent.keyDown(window, { code: "Escape" });
  expect(screen.getByText("Ctrl+Alt+Space")).toBeVisible();
  fireEvent.keyDown(window, { code: "F10" }); // không còn đợi phím nữa
  expect(changes).toEqual([{ kind: "talkKey", value: "Ctrl+Alt+Space" }]);
});

test("phím không dùng được thì nói vì sao, và phím cũ còn nguyên", async () => {
  const user = userEvent.setup();
  show({ refuse: "BAD_SHORTCUT" });
  await user.click(await screen.findByRole("button", { name: text.settings.change }));
  fireEvent.keyDown(window, { code: "KeyA" });
  expect(await screen.findByRole("alert")).toHaveTextContent(text.errors.BAD_SHORTCUT);
  expect(screen.getByText("F9")).toBeVisible();
});

test("phím mới đã có chủ thì nói rõ của ai, ngay chỗ đổi phím", async () => {
  const talkKey = { shortcut: "F10", status: { kind: "taken" as const, by: "Chụp màn hình" } };
  show({ engine: { ...idle, talkKey } });
  const why = await screen.findByRole("alert");
  expect(why).toHaveTextContent(text.talkKey.taken("F10", "Chụp màn hình"));
});

test("tắt lịch sử là xóa hết, nên phải hỏi lại trước", async () => {
  const user = userEvent.setup();
  const changes = show();
  const keep = await select(text.settings.keepHistory);
  await user.selectOptions(keep, text.settings.keep.nothing);
  expect(screen.getByRole("alert")).toHaveTextContent(text.settings.eraseWarning);
  expect(changes).toEqual([]);
  await user.click(screen.getByRole("button", { name: text.settings.cancel }));
  expect(keep).toHaveValue("fourteenDays");
  expect(changes).toEqual([]);

  await user.selectOptions(keep, text.settings.keep.nothing);
  await user.click(screen.getByRole("button", { name: text.settings.erase }));
  expect(changes).toEqual([{ kind: "keepHistory", value: "nothing" }]);
  await act(async () => Promise.resolve());
  expect(keep).toHaveValue("nothing");
  await user.selectOptions(keep, text.settings.keep.forever); // bật lại thì không mất gì
  expect(changes).toContainEqual({ kind: "keepHistory", value: "forever" });
});

test("không ghi được thì báo, và ô về đúng giá trị đang có", async () => {
  const user = userEvent.setup();
  show({ refuse: "SETTINGS_NOT_SAVED" });
  const language = await select(text.settings.language);
  await user.selectOptions(language, text.settings.languages.en);
  expect(await screen.findByRole("alert")).toHaveTextContent(text.errors.SETTINGS_NOT_SAVED);
  expect(language).toHaveValue("system");
});

test("tên phím theo vị trí trên bàn phím, không theo bộ gõ", () => {
  const press = (init: KeyboardEventInit) => shortcutOf(new KeyboardEvent("keydown", init));
  expect(press({ code: "KeyW", key: "ư", ctrlKey: true, shiftKey: true })).toBe("Ctrl+Shift+W");
  expect(press({ code: "Digit5", key: "ê", metaKey: true })).toBe("Super+5");
  expect(press({ code: "F9" })).toBe("F9");
  expect(press({ code: "F24" })).toBe("F24");
  expect(press({ code: "ArrowUp", altKey: true })).toBe("Alt+Up");
  for (const code of ["ShiftLeft", "MetaRight", "IntlRo", "", "F1x"]) {
    expect(press({ code }), code).toBeNull();
  }
});
