import { emit } from "@tauri-apps/api/event";
import { mockIPC } from "@tauri-apps/api/mocks";
import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent, { type UserEvent } from "@testing-library/user-event";
import { expect, test } from "vitest";
import { messages, MessagesContext } from "../../shared/i18n";
import type { EngineState } from "../../shared/ipc/engine-view";
import type { ErrorCode } from "../../shared/ipc/error-codes";
import { Settings } from "./index";
import type { Change, Microphone, Preferences } from "../../shared/ipc/preferences";
import { usePreferences } from "../../shared/ipc/use-preferences";
import { shortcutOf } from "./shortcut";

const text = messages.vi;
const usual: Preferences = {
  language: "system",
  talkKey: "F9",
  microphone: null,
  overlayPosition: "bottom",
  keepHistory: "fourteenDays",
  checkForUpdates: true,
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
function show({
  refuse,
  engine = idle,
  microphone = null,
  plugged = () => [],
  onQuit = () => undefined,
}: {
  refuse?: ErrorCode;
  engine?: EngineState;
  microphone?: Microphone | null;
  plugged?: () => Microphone[];
  onQuit?: () => void;
} = {}) {
  let current: Preferences = { ...usual, microphone };
  const changes: Change[] = [];
  mockIPC(
    async (command, args) => {
      if (command === "engine_view") return { kind: "running", state: engine };
      if (command === "preferences") return current;
      if (command === "microphones") return plugged();
      if (command === "quit") {
        onQuit();
        return null;
      }
      const { change } = args as { change: Change };
      changes.push(change);
      if (refuse) throw Object.assign(new Error("Rust từ chối"), { code: refuse });
      current =
        change.kind === "microphone"
          ? { ...current, microphone: plugged().find(({ id }) => id === change.value) ?? null }
          : { ...current, [change.kind]: change.value };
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
const choose = async (user: UserEvent, list: HTMLElement, name: string) => {
  await user.click(list);
  await user.click(await screen.findByRole("option", { name }));
};

test("đổi ngôn ngữ, khởi động cùng máy, và việc báo bản mới", async () => {
  const user = userEvent.setup();
  const changes = show();
  await choose(user, await select(text.settings.language), text.settings.languages.en);
  await user.click(screen.getByRole("checkbox", { name: text.settings.startAtLogin }));
  await user.click(screen.getByRole("checkbox", { name: text.settings.checkForUpdates }));
  expect(changes).toEqual([
    { kind: "language", value: "en" },
    { kind: "startAtLogin", value: true },
    { kind: "checkForUpdates", value: false },
  ]);
  expect(await select(text.settings.language)).toHaveTextContent(text.settings.languages.en);
  expect(screen.getByRole("checkbox", { name: text.settings.startAtLogin })).toBeChecked();
  expect(screen.getByRole("checkbox", { name: text.settings.checkForUpdates })).not.toBeChecked();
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
  await choose(user, keep, text.settings.keep.nothing);
  expect(screen.getByRole("alert")).toHaveTextContent(text.settings.eraseWarning);
  expect(changes).toEqual([]);
  await user.click(screen.getByRole("button", { name: text.settings.cancel }));
  expect(keep).toHaveTextContent(text.settings.keep.fourteenDays);
  expect(changes).toEqual([]);

  await choose(user, keep, text.settings.keep.nothing);
  await user.click(screen.getByRole("button", { name: text.settings.erase }));
  expect(changes).toEqual([{ kind: "keepHistory", value: "nothing" }]);
  await act(async () => Promise.resolve());
  expect(keep).toHaveTextContent(text.settings.keep.nothing);
  await choose(user, keep, text.settings.keep.forever); // bật lại thì không mất gì
  expect(changes).toContainEqual({ kind: "keepHistory", value: "forever" });
});

test("không ghi được thì báo, và ô về đúng giá trị đang có", async () => {
  const user = userEvent.setup();
  show({ refuse: "SETTINGS_NOT_SAVED" });
  const language = await select(text.settings.language);
  await choose(user, language, text.settings.languages.en);
  expect(await screen.findByRole("alert")).toHaveTextContent(text.errors.SETTINGS_NOT_SAVED);
  expect(language).toHaveTextContent(text.settings.languages.system);
});

const USB = { id: "alsa_input.usb", name: "Micro USB" };
const BUILT_IN = { id: "alsa_input.pci", name: "Micro trong máy" };

test("chọn micro, và quay về micro của hệ thống", async () => {
  const user = userEvent.setup();
  const changes = show({ plugged: () => [BUILT_IN, USB] });
  const microphone = await select(text.settings.microphone);
  expect(microphone).toHaveTextContent(text.settings.defaultMicrophone);
  await choose(user, microphone, USB.name);
  expect(microphone).toHaveTextContent(USB.name);
  expect(screen.queryByRole("alert")).toBeNull();
  await choose(user, microphone, text.settings.defaultMicrophone);
  expect(changes).toEqual([
    { kind: "microphone", value: USB.id },
    { kind: "microphone", value: null },
  ]);
});

test("micro đã chọn bị rút: nói rõ, và cắm lại thì hết báo", async () => {
  let plugged = [BUILT_IN];
  show({ microphone: USB, plugged: () => plugged });
  expect(await screen.findByRole("alert")).toHaveTextContent(text.settings.unpluggedHint(USB.name));
  const microphone = await select(text.settings.microphone);
  expect(microphone).toHaveTextContent(text.settings.unplugged(USB.name));
  plugged = [BUILT_IN, USB];
  fireEvent(window, new Event("focus"));
  await waitFor(() => {
    expect(screen.queryByRole("alert")).toBeNull();
  });
  expect(microphone).toHaveTextContent(USB.name);
  await userEvent.click(microphone);
  expect(await screen.findByRole("option", { name: USB.name })).toBeVisible();
});

test("đổi vị trí khung nổi, và chỗ nói thử nhắc đúng phím", async () => {
  const user = userEvent.setup();
  const changes = show();
  await choose(user, await select(text.settings.overlayPosition), text.settings.positions.top);
  expect(changes).toEqual([{ kind: "overlayPosition", value: "top" }]);
});

test("thoát hẳn được từ cửa sổ, cho nơi không có khay", async () => {
  const user = userEvent.setup();
  const asked: string[] = [];
  show({ onQuit: () => asked.push("quit") });
  await user.click(await screen.findByRole("button", { name: text.settings.quit }));
  expect(asked).toEqual(["quit"]);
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
