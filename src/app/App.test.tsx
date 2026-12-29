import { emit } from "@tauri-apps/api/event";
import { mockIPC } from "@tauri-apps/api/mocks";
import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { messages, MessagesContext } from "../shared/i18n";
import type { EngineState } from "../shared/ipc/engine-view";
import type { ErrorCode } from "../shared/ipc/error-codes";
import type { Change, Preferences } from "../shared/ipc/preferences";
import type { Browser, Source } from "../shared/ipc/sources";
import { App } from "./App";

const text = messages.vi;
function profile(directory: string, name: string, hasPicture = false): Browser["profiles"][number] {
  return { directory, name, hasPicture, colors: null };
}
const CHROME: Browser = {
  id: "chrome",
  profiles: [profile("Default", "Cá nhân"), profile("Profile 1", "Công ty")],
};
const BRAVE: Browser = { id: "brave", profiles: [profile("Default", "Hồ sơ 1")] };
const claude: Source = { site: "claude", browser: "chrome", profile: "Default" };
const grok: Source = { site: "grok", browser: "chrome", profile: "Default" };

interface Machine {
  sources?: Source[];
  setUp?: boolean;
  browsers?: Browser[];
  states?: EngineState["sources"];
  refuse?: ErrorCode;
}

/** Rust giả. Trả về những gì giao diện đã yêu cầu. */
function show(machine: Machine = {}) {
  const { sources = [], setUp = false, browsers = [CHROME, BRAVE], states = [] } = machine;
  let current: Preferences = {
    language: "vi",
    talkKey: "F9",
    microphone: null,
    overlayPosition: "bottom",
    keepHistory: "fourteenDays",
    checkForUpdates: true,
    sources,
    setUp,
    startAtLogin: false,
  };
  const changes: Change[] = [];
  const shown: unknown[] = [];
  const unblocked: unknown[] = [];
  const asked: unknown[] = [];
  const state: EngineState = {
    extension: "connected",
    sources: states,
    recording: null,
    processing: null,
    lastTurn: null,
    talkKey: null,
    history: null,
    overlay: { kind: "hidden" },
  };
  mockIPC(
    async (command, args) => {
      switch (command) {
        case "engine_view":
          return { kind: "running", state };
        case "preferences":
          return current;
        case "browser_choices":
          return browsers;
        case "profile_picture":
          asked.push(args);
          return new ArrayBuffer(8);
        case "microphones":
          return [];
        case "new_version":
          return null;
        case "history_page":
          return { entries: [], more: false };
        case "show_source":
          shown.push(args);
          return null;
        case "unblock_microphone":
          unblocked.push(args);
          if (machine.refuse) {
            throw Object.assign(new Error("trình duyệt vẫn chặn"), { code: machine.refuse });
          }
          return null;
      }
      const { change } = args as { change: Change };
      changes.push(change);
      if (machine.refuse) {
        throw Object.assign(new Error("Rust từ chối"), { code: machine.refuse });
      }
      current =
        change.kind === "setUp"
          ? { ...current, sources: change.value, setUp: true }
          : { ...current, [change.kind]: change.value };
      await emit("preferences", current);
      return null;
    },
    { shouldMockEvents: true },
  );
  render(
    <MessagesContext value={text}>
      <App />
    </MessagesContext>,
  );
  return { changes, shown, unblocked, asked };
}

const sourceList = () => screen.findByRole("region", { name: text.sources.title });
const names = (list: HTMLElement) =>
  within(list)
    .getAllByRole("listitem")
    .map((row) => row.querySelector(".name")?.textContent);

test("lần đầu: nói rõ giọng nói đi đâu, rồi mới hỏi đang dùng Claude ở đâu", async () => {
  const user = userEvent.setup();
  const { changes } = show();
  const where = await screen.findByRole("combobox", { name: text.welcome.where });
  for (const fact of text.welcome.facts) expect(screen.getByText(fact)).toBeVisible();
  expect(screen.queryByRole("region", { name: text.settings.title })).toBeNull();
  expect(changes).toEqual([]);

  await user.click(where);
  const places = await screen.findAllByRole("option");
  // Chữ cái trong vòng tròn chỉ để nhìn; tên của mục là phần chữ cạnh nó.
  expect(places.map((place) => place.querySelector(".select-value")?.textContent)).toEqual([
    "Chrome · Cá nhân",
    "Chrome · Công ty",
    "Brave",
  ]);
  await user.click(screen.getByRole("option", { name: "Chrome · Công ty" }));
  await user.click(screen.getByRole("checkbox", { name: "Gemini" }));
  // Nút dính đáy cửa sổ, nên câu cạnh nó phải cho biết đúng thứ sắp được lưu.
  const agree = screen.getByRole("button", { name: text.welcome.agree });
  expect(agree).toHaveAccessibleDescription(
    text.welcome.summary("Claude, Grok, Gemini", "Chrome · Công ty"),
  );
  await user.click(agree);
  const place = { browser: "chrome", profile: "Profile 1" };
  expect(changes).toEqual([
    {
      kind: "setUp",
      value: [
        { site: "claude", ...place },
        { site: "grok", ...place },
        { site: "gemini", ...place },
      ],
    },
  ]);
  expect(names(await sourceList())).toEqual(["Claude", "Grok", "Gemini"]);
});

test("lần đầu: phải chọn ít nhất một trang", async () => {
  const user = userEvent.setup();
  show();
  await user.click(await screen.findByRole("checkbox", { name: "Claude" }));
  await user.click(screen.getByRole("checkbox", { name: "Grok" }));
  expect(screen.getByRole("button", { name: text.welcome.agree })).toBeDisabled();
  expect(screen.getByText(text.welcome.chooseOne)).toBeVisible();
});

test("lần đầu: không ghi được thì ở lại màn hình đầu và nói vì sao", async () => {
  const user = userEvent.setup();
  show({ refuse: "SETTINGS_NOT_SAVED" });
  await user.click(await screen.findByRole("button", { name: text.welcome.agree }));
  expect(await screen.findByRole("alert")).toHaveTextContent(text.errors.SETTINGS_NOT_SAVED);
  expect(screen.getByRole("button", { name: text.welcome.agree })).toBeVisible();
});

test("máy không có trình duyệt nào dùng được thì nói rõ, không cho bắt đầu", async () => {
  show({ browsers: [] });
  expect(await screen.findByRole("alert")).toHaveTextContent(text.welcome.noBrowser);
  expect(screen.queryByRole("button", { name: text.welcome.agree })).toBeNull();
});

test("đổi nguồn: thứ tự, tài khoản, thêm và bỏ", async () => {
  const user = userEvent.setup();
  const { changes } = show({ sources: [claude, grok], setUp: true });
  const list = await sourceList();
  await user.click(await within(list).findByRole("button", { name: text.sources.moveUp("Grok") }));
  expect(names(list)).toEqual(["Grok", "Claude"]);
  expect(within(list).getByRole("button", { name: text.sources.moveUp("Grok") })).toBeDisabled();

  const place = within(list).getByRole("combobox", { name: text.sources.place("Claude") });
  await user.click(place);
  await user.click(await screen.findByRole("option", { name: "Brave" }));
  await user.click(within(list).getByRole("button", { name: text.sources.add("Gemini") }));
  await user.click(within(list).getByRole("button", { name: text.sources.remove("Grok") }));
  const claudeInBrave: Source = { site: "claude", browser: "brave", profile: "Default" };
  const gemini: Source = { ...grok, site: "gemini" };
  expect(changes).toEqual([
    { kind: "sources", value: [grok, claude] },
    { kind: "sources", value: [grok, claudeInBrave] },
    { kind: "sources", value: [grok, claudeInBrave, gemini] },
    { kind: "sources", value: [claudeInBrave, gemini] },
  ]);
  await user.click(within(list).getByRole("button", { name: text.sources.remove("Gemini") }));
  expect(within(list).getByRole("button", { name: text.sources.remove("Claude") })).toBeDisabled();
});

test("mỗi nguồn nói rõ tình trạng; cần đăng nhập thì có nút đưa đúng trang đó ra", async () => {
  const user = userEvent.setup();
  const { shown } = show({
    sources: [claude, grok],
    setUp: true,
    states: [
      { host: "claude.ai", status: "ready" },
      { host: "grok.com", status: "needsSignIn" },
      { host: "x.localhost", status: "opening" },
    ],
  });
  const list = await sourceList();
  expect(await within(list).findByText(text.sources.status.ready)).toBeVisible();
  expect(names(list)).toEqual(["Claude", "Grok", "x.localhost"]);
  expect(within(list).getByText(text.sources.status.needsSignIn)).toBeVisible();
  await user.click(within(list).getByRole("button", { name: text.sources.signIn }));
  expect(shown).toEqual([{ host: "grok.com" }]);
  expect(within(list).queryByRole("button", { name: text.sources.look })).toBeNull();
});

test("trang bị chặn micro: bấm một nút là cho phép, không cho phép được thì nói phải làm gì", async () => {
  const user = userEvent.setup();
  const { shown, unblocked } = show({
    sources: [claude, grok],
    setUp: true,
    states: [
      { host: "claude.ai", status: "ready" },
      { host: "grok.com", status: "microphoneBlocked" },
    ],
    refuse: "PAGE_MICROPHONE_BLOCKED",
  });
  const list = await sourceList();
  expect(await within(list).findByText(text.sources.status.microphoneBlocked)).toBeVisible();
  await user.click(within(list).getByRole("button", { name: text.sources.allowMicrophone }));
  expect(unblocked).toEqual([{ host: "grok.com" }]);
  expect(shown).toEqual([]);
  expect(await within(list).findByRole("alert")).toHaveTextContent(
    text.errors.PAGE_MICROPHONE_BLOCKED,
  );
});

test("tài khoản đã chọn không còn trên máy thì vẫn hiện ra, không giả vờ là cái khác", async () => {
  show({ sources: [{ ...claude, profile: "Profile 9" }], setUp: true, browsers: [CHROME] });
  const list = await sourceList();
  const place = await within(list).findByRole("combobox", { name: text.sources.place("Claude") });
  expect(place).toHaveTextContent("Chrome · Profile 9");
  await act(async () => Promise.resolve());
});

test("trang chính có chỗ nói thử; lịch sử và cài đặt ở tab riêng, đi được bằng bàn phím", async () => {
  const user = userEvent.setup();
  show({ sources: [claude], setUp: true });
  const box = await screen.findByRole("textbox", { name: text.settings.tryIt });
  expect(box).toHaveAttribute("placeholder", expect.stringContaining("F9"));
  expect(screen.queryByRole("region", { name: text.settings.title })).toBeNull();
  // Engine này không giữ lịch sử thì không có tab lịch sử.
  expect(screen.queryByRole("tab", { name: text.tabs.history })).toBeNull();
  await user.click(screen.getByRole("tab", { name: text.tabs.home }));
  await user.keyboard("{ArrowRight}");
  expect(screen.getByRole("tab", { name: text.tabs.settings })).toHaveAttribute(
    "aria-selected",
    "true",
  );
  expect(screen.getByRole("region", { name: text.settings.title })).toBeVisible();
});

test("trình duyệt chưa có extension thì chỉ từng bước cài, chép được địa chỉ", async () => {
  const user = userEvent.setup();
  show({
    sources: [claude, grok],
    setUp: true,
    states: [
      { host: "claude.ai", status: "noExtension" },
      { host: "grok.com", status: "noExtension" },
    ],
  });
  const guide = await screen.findByRole("region", { name: text.extensionGuide.title });
  expect(guide).toHaveTextContent(text.extensionGuide.openAddress("Chrome · Cá nhân"));
  const copy = within(guide).getByRole("button", {
    name: text.extensionGuide.copy("chrome://extensions"),
  });
  await user.click(copy);
  await expect(navigator.clipboard.readText()).resolves.toBe("chrome://extensions");
});

test("đã có extension thì không hiện hướng dẫn", async () => {
  show({ sources: [claude], setUp: true, states: [{ host: "claude.ai", status: "ready" }] });
  await within(await sourceList()).findByText(text.sources.status.ready);
  expect(screen.queryByRole("region", { name: text.extensionGuide.title })).toBeNull();
});

test.each([
  ["Mozilla/5.0 (X11; Linux x86_64)", "linux"],
  ["Mozilla/5.0 (Windows NT 10.0; Win64; x64)", "windows"],
])("hướng dẫn chỉ đúng chỗ lấy tiện ích: %s", async (agent, system) => {
  const spy = vi.spyOn(navigator, "userAgent", "get").mockReturnValue(agent);
  show({ sources: [claude], setUp: true, states: [{ host: "claude.ai", status: "noExtension" }] });
  const guide = await screen.findByRole("region", { name: text.extensionGuide.title });
  const download = within(guide).queryByRole("button", { name: text.extensionGuide.openDownload });
  expect(download !== null).toBe(system === "windows");
  expect(within(guide).queryByText("/usr/share/voice-bridge/extension") !== null).toBe(
    system === "linux",
  );
  spy.mockRestore();
});

test("lỡ bỏ một trang thì hoàn tác được, đúng thứ tự và tài khoản cũ", async () => {
  const user = userEvent.setup();
  const work: Source = { ...grok, profile: "Profile 1" };
  const { changes } = show({ sources: [claude, work], setUp: true });
  const list = await sourceList();
  await user.click(within(list).getByRole("button", { name: text.sources.remove("Claude") }));
  expect(within(list).getByRole("status")).toHaveTextContent(text.sources.removed("Claude"));
  await user.click(within(list).getByRole("button", { name: text.sources.undo }));
  expect(changes.at(-1)).toEqual({ kind: "sources", value: [claude, work] });
  expect(names(list)).toEqual(["Claude", "Grok"]);
  expect(within(list).queryByRole("status")).toBeNull();
});

test("không ghi được thì không nói là đã bỏ trang", async () => {
  const user = userEvent.setup();
  show({ sources: [claude, grok], setUp: true, refuse: "SETTINGS_NOT_SAVED" });
  const list = await sourceList();
  await user.click(within(list).getByRole("button", { name: text.sources.remove("Grok") }));
  expect(await screen.findByText(text.errors.SETTINGS_NOT_SAVED)).toBeVisible();
  expect(names(list)).toEqual(["Claude", "Grok"]);
  expect(within(list).queryByRole("status")).toBeNull();
});

test("profile có ảnh thì hỏi Rust đúng profile đó, một lần, rồi vẽ; không có thì hiện chữ cái đầu", async () => {
  const user = userEvent.setup();
  const drawImage = vi.fn();
  vi.stubGlobal(
    "createImageBitmap",
    vi.fn(() => Promise.resolve({})),
  );
  const context = vi
    .spyOn(HTMLCanvasElement.prototype, "getContext")
    .mockReturnValue({ drawImage, clearRect: vi.fn() } as unknown as CanvasRenderingContext2D);
  const colors = { background: "#ffffff", text: "#008577" };
  const chrome: Browser = {
    id: "chrome",
    profiles: [profile("Default", "Cá nhân", true), { ...profile("Profile 1", "Công ty"), colors }],
  };
  const { asked } = show({ sources: [claude], setUp: true, browsers: [chrome, BRAVE] });
  const list = await sourceList();
  const place = await within(list).findByRole("combobox", { name: text.sources.place("Claude") });
  await waitFor(() => {
    expect(drawImage).toHaveBeenCalled();
  });
  await user.click(place);
  const work = await screen.findByRole("option", { name: "Chrome · Công ty" });
  const initial = within(work).getByText("C");
  expect(initial).toHaveStyle({ color: "rgb(0, 133, 119)" });
  // Trình duyệt chỉ có một tài khoản và không có ảnh: chỉ logo của nó.
  const brave = screen.getByRole("option", { name: "Brave" });
  expect(brave.querySelector(".avatar")).toBeNull();
  expect(asked).toEqual([{ browser: "chrome", profile: "Default" }]);
  context.mockRestore();
  vi.unstubAllGlobals();
});
