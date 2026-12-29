/** Quyền micro mà `ext/background.js` cấp và trả lại, với một `chrome` giả đủ dùng cho việc đó. */
import { readFileSync } from "node:fs";
import path from "node:path";
import vm from "node:vm";
import { expect, test, vi } from "vitest";

const code = readFileSync(path.join(import.meta.dirname, "../../ext/background.js"), "utf8");

type Setting = "allow" | "block" | "ask";
type Port = {
  name: string;
  sender: { frameId: number; url: string; tab: { id: number } };
  postMessage: (message: unknown) => void;
  onMessage: { addListener: () => void };
  onDisconnect: { addListener: () => void };
};

type Socket = {
  readyState: number;
  send: () => void;
  onmessage?: (event: { data: string }) => Promise<void>;
};

const CLAUDE = "https://claude.ai/";
const GROK = "https://grok.com/";
const hostOf = (origin: string) => new URL(origin).hostname;

/** `user`: điều người dùng đã chọn trong cài đặt Chrome. Luật của tiện ích đè lên nó, như trong Chrome thật. */
function start(user: Record<string, Setting> = {}, installType = "development") {
  const rules = new Map<string, Setting>();
  const saved: Record<string, unknown> = {};
  const event = () => ({ addListener: vi.fn<(listener: (value: Port) => void) => void>() });
  const onConnect = event();
  const app: Socket = { readyState: 1, send: vi.fn() };
  class FakeSocket {
    constructor() {
      return app;
    }
  }
  const microphone = {
    get: ({ primaryUrl }: { primaryUrl: string }) =>
      Promise.resolve({ setting: rules.get(`${primaryUrl}*`) ?? user[primaryUrl] ?? "ask" }),
    set: ({ primaryPattern, setting }: { primaryPattern: string; setting: Setting }) => {
      rules.set(primaryPattern, setting);
      return Promise.resolve();
    },
    clear: () => {
      rules.clear();
      return Promise.resolve();
    },
  };
  const chrome = {
    runtime: { getManifest: () => ({ version: "1" }), onInstalled: event(), onConnect },
    management: { getSelf: () => Promise.resolve({ installType }) },
    storage: {
      session: { get: () => Promise.resolve({}), set: () => Promise.resolve() },
      local: {
        get: () => Promise.resolve({ ...saved }),
        set: (values: object) => Promise.resolve(Object.assign(saved, values)),
      },
      onChanged: event(),
    },
    tabs: { onUpdated: event(), onRemoved: event() },
    alarms: { create: vi.fn(), onAlarm: event() },
    contentSettings: { microphone },
  };
  vm.runInNewContext(code, { chrome, WebSocket: FakeSocket, URL, console, setTimeout: vi.fn() });

  const tell = async (message: object) => {
    await app.onmessage?.({ data: JSON.stringify(message) });
  };
  return {
    /** Các trang đang được tiện ích cho phép. */
    allowed: () => [...rules.keys()].sort(),
    /** Một cửa sổ chat nối tới. Trả về những gì tiện ích nói với nó. */
    open(origin: string) {
      const postMessage = vi.fn();
      const port: Port = {
        name: `mã của ${origin}`,
        sender: { frameId: 0, url: `${origin}new?x=1`, tab: { id: 1 } },
        postMessage,
        onMessage: { addListener: vi.fn() },
        onDisconnect: { addListener: vi.fn() },
      };
      onConnect.addListener.mock.calls[0]?.[0](port);
      return postMessage;
    },
    allow: (origin: string, tab = `mã của ${origin}`) =>
      tell({ type: "allowMicrophone", host: hostOf(origin), tab }),
    /** Người dùng bấm "Cho phép micro" trong ứng dụng. */
    unblock: (origin: string) =>
      tell({
        type: "allowMicrophone",
        host: hostOf(origin),
        tab: `mã của ${origin}`,
        byUser: true,
      }),
    use: (...origins: string[]) => tell({ type: "microphoneSites", hosts: origins.map(hostOf) }),
  };
}

test("nối tới thôi thì chưa được cấp, ứng dụng xác nhận mới cấp, rồi hỏi lại trang", async () => {
  const extension = start();
  const page = extension.open(CLAUDE);
  expect(extension.allowed()).toEqual([]);
  await extension.allow(CLAUDE, "mã lạ");
  expect(extension.allowed()).toEqual([]);
  await extension.allow(CLAUDE);
  expect(extension.allowed()).toEqual([`${CLAUDE}*`]);
  expect(page).toHaveBeenCalledWith({ type: "probe" });
});

test("trang người dùng đã chặn hay đã cho phép thì để yên, và không hỏi lại mãi", async () => {
  for (const setting of ["block", "allow"] as const) {
    const extension = start({ [CLAUDE]: setting });
    const page = extension.open(CLAUDE);
    await extension.allow(CLAUDE);
    expect(extension.allowed()).toEqual([]);
    expect(page).not.toHaveBeenCalled();
  }
});

test("người dùng bấm cho phép thì mở được trang họ từng chặn, thôi dùng thì trang lại bị chặn như cũ", async () => {
  const extension = start({ [CLAUDE]: "block" });
  const page = extension.open(CLAUDE);
  await extension.unblock(CLAUDE);
  expect(extension.allowed()).toEqual([`${CLAUDE}*`]);
  expect(page).toHaveBeenCalledWith({ type: "probe" });
  await extension.use(GROK);
  expect(extension.allowed()).toEqual([]);
});

test("cấp hai lần thì chỉ hỏi lại trang một lần", async () => {
  const extension = start();
  const page = extension.open(CLAUDE);
  await Promise.all([extension.allow(CLAUDE), extension.allow(CLAUDE)]);
  expect(page).toHaveBeenCalledTimes(1);
});

test("chưa đồng ý ở trang giới thiệu thì không cấp gì", async () => {
  const extension = start({}, "normal");
  extension.open(CLAUDE);
  await extension.allow(CLAUDE);
  expect(extension.allowed()).toEqual([]);
});

test("thôi dùng một trang thì chỉ trả lại quyền của trang đó, dùng lại thì cấp lại", async () => {
  const extension = start();
  for (const origin of [CLAUDE, GROK]) {
    extension.open(origin);
    await extension.allow(origin);
  }
  await extension.use(CLAUDE, GROK);
  expect(extension.allowed()).toEqual([`${CLAUDE}*`, `${GROK}*`]);
  await extension.use(GROK);
  expect(extension.allowed()).toEqual([`${GROK}*`]);
  await extension.allow(CLAUDE);
  expect(extension.allowed()).toEqual([`${CLAUDE}*`, `${GROK}*`]);
});
