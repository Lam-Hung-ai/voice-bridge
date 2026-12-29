import { spawn, type ChildProcess } from "node:child_process";
import { once } from "node:events";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { connect, createServer, type AddressInfo } from "node:net";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

/** Mặc định là bản vừa dựng; bản phát hành thì trỏ tới tệp trong gói đã cài. */
const APP = resolve(process.env["VOICE_BRIDGE_APP"] ?? "target/debug/voice-bridge");

async function freePort(): Promise<number> {
  const server = createServer().listen(0, "127.0.0.1");
  await once(server, "listening");
  const { port } = server.address() as AddressInfo;
  server.close();
  return port;
}

async function until(what: string, done: () => boolean | Promise<boolean>): Promise<void> {
  for (const end = Date.now() + 15_000; Date.now() < end; await sleep(50)) {
    if (await done()) return;
  }
  throw new Error(`chờ quá 15 giây: ${what}`);
}

const answers = (where: { port: number; host: string } | { path: string }) =>
  new Promise<boolean>((tell) => {
    const socket = connect(where, () => {
      socket.destroy();
      tell(true);
    });
    socket.on("error", () => {
      tell(false);
    });
  });

/**
 * Một máy riêng cho mỗi bài thử: màn hình ảo, thư mục nhà, cổng và socket của nó. Không đụng gì tới ứng dụng, cài đặt hay lịch sử thật.
 *
 * Trình điều khiển là của WebKit, nằm ngoài ứng dụng, nên thử được đúng bản phát hành mà không phải nhúng gì vào đó.
 */
export class Machine {
  private readonly home = mkdtempSync(join(tmpdir(), "voice-bridge-native-"));
  private readonly started: ChildProcess[] = [];
  private driverPort = 0;

  private readonly socket = join(this.home, "socket");
  readonly settingsFile = join(this.home, "settings.json");
  readonly logs = join(this.home, "logs");

  /** `prepare` đặt thêm tệp vào thư mục nhà của máy này; chương trình để ở `bin/` thì ứng dụng tìm thấy. */
  static async start(settings: object, prepare?: (home: string) => void): Promise<Machine> {
    const machine = new Machine();
    try {
      prepare?.(machine.home);
      writeFileSync(machine.settingsFile, JSON.stringify(settings));
      await machine.boot();
      return machine;
    } catch (error) {
      machine.stop();
      throw error;
    }
  }

  private async boot() {
    if (!existsSync(APP)) throw new Error(`chưa dựng ${APP}`);
    const runtime = join(this.home, "run");
    mkdirSync(runtime, { mode: 0o700 });

    const screen = spawn("/usr/bin/Xvfb", ["-displayfd", "3", "-screen", "0", "1280x1024x24"], {
      stdio: ["ignore", "ignore", "ignore", "pipe"],
    });
    this.started.push(screen);
    const [number] = (await once(screen.stdio[3] as NodeJS.ReadableStream, "data")) as [Buffer];

    this.driverPort = await freePort();
    const { PATH, LANG, LD_LIBRARY_PATH } = process.env;
    const driver = spawn("/usr/bin/WebKitWebDriver", [`--port=${String(this.driverPort)}`], {
      stdio: "ignore",
      detached: true, // để dọn được cả ứng dụng do nó mở
      env: {
        PATH: `${join(this.home, "bin")}:${PATH ?? ""}`,
        LANG,
        LD_LIBRARY_PATH,
        HOME: this.home,
        USER: "nguoi-dung-thu",
        DISPLAY: `:${number.toString().trim()}`,
        GDK_BACKEND: "x11",
        LIBGL_ALWAYS_SOFTWARE: "1",
        DBUS_SESSION_BUS_ADDRESS: "disabled:",
        XDG_RUNTIME_DIR: runtime,
        TAURI_WEBVIEW_AUTOMATION: "true",
        VOICE_BRIDGE_SOCK: this.socket,
        VOICE_BRIDGE_PORT: String(await freePort()),
        VOICE_BRIDGE_STATS: join(this.home, "state", "turns.jsonl"),
        VOICE_BRIDGE_SETTINGS: this.settingsFile,
        VOICE_BRIDGE_LOGS: this.logs,
        VOICE_BRIDGE_SITES: "",
        VOICE_BRIDGE_TALK_KEY: "",
        VOICE_BRIDGE_UPDATES: "",
      },
    });
    this.started.push(driver);
    await until("trình điều khiển sẵn sàng", () =>
      answers({ port: this.driverPort, host: "127.0.0.1" }),
    );
  }

  /** Mở ứng dụng như người dùng mở, rồi đứng ở cửa sổ chính. */
  async open(): Promise<App> {
    const app = await App.launch(`http://127.0.0.1:${String(this.driverPort)}/session`);
    await app.show("main");
    return app;
  }

  /** Ứng dụng còn chạy thì engine bên trong nó còn trả lời ở socket. */
  isRunning(): Promise<boolean> {
    return answers({ path: this.socket });
  }

  settings(): Record<string, unknown> {
    return JSON.parse(readFileSync(this.settingsFile, "utf8")) as Record<string, unknown>;
  }

  stop() {
    for (const { pid } of this.started.reverse()) {
      if (pid === undefined) continue;
      for (const target of [-pid, pid]) {
        try {
          process.kill(target, "SIGKILL");
        } catch {
          // Đã tự thoát, hoặc không đứng đầu nhóm nào.
        }
      }
    }
    rmSync(this.home, { recursive: true, force: true, maxRetries: 5 });
  }
}

/** Khóa mà chuẩn WebDriver dùng để gọi tên một phần tử. */
const ELEMENT = "element-6066-11e4-a52e-4f735466cecf";

async function ask(url: string, method = "GET", body?: object): Promise<unknown> {
  const answer = await fetch(url, {
    method,
    headers: { "content-type": "application/json" },
    ...(body && { body: JSON.stringify(body) }),
    signal: AbortSignal.timeout(20_000),
  });
  const { value } = (await answer.json()) as { value: unknown };
  if (!answer.ok) throw new Error(`${method} ${new URL(url).pathname}: ${JSON.stringify(value)}`);
  return value;
}

/** Ứng dụng đang mở. Phần tử tìm bằng XPath, và lệnh nào cũng đợi nó hiện ra như người dùng đợi. */
export class App {
  private constructor(private readonly session: string) {}

  static async launch(url: string): Promise<App> {
    const capabilities = { alwaysMatch: { "webkitgtk:browserOptions": { binary: APP } } };
    const { sessionId } = (await ask(url, "POST", { capabilities })) as { sessionId: string };
    return new App(`${url}/${sessionId}`);
  }

  async show(window: "main" | "overlay") {
    const wanted = window === "main" ? "/" : "/overlay.html";
    await until(`cửa sổ ${window}`, async () => {
      for (const handle of (await ask(`${this.session}/window/handles`)) as string[]) {
        await ask(`${this.session}/window`, "POST", { handle });
        const at = (await ask(`${this.session}/url`)) as string;
        if (new URL(at).pathname === wanted) return true;
      }
      return false;
    });
  }

  private async find(xpath: string): Promise<string | undefined> {
    const query = { using: "xpath", value: xpath };
    const found = (await ask(`${this.session}/elements`, "POST", query)) as Record<
      string,
      string
    >[];
    return found[0]?.[ELEMENT];
  }

  async has(xpath: string): Promise<boolean> {
    return (await this.find(xpath)) !== undefined;
  }

  async see(xpath: string): Promise<string> {
    let element: string | undefined;
    await until(xpath, async () => {
      element = await this.find(xpath);
      return (
        element !== undefined &&
        (await ask(`${this.session}/element/${element}/displayed`)) === true
      );
    });
    return `${this.session}/element/${element ?? ""}`;
  }

  /** Lúc vừa mở, dữ liệu tới dần và đẩy các nút xuống. Đợi nút đứng yên rồi mới bấm, nếu không thì bấm vào chỗ cũ của nó. */
  async click(xpath: string) {
    const element = await this.see(xpath);
    let before = "";
    await until(`${xpath} đứng yên`, async () => {
      const at = JSON.stringify(await ask(`${element}/rect`));
      const still = at === before;
      before = at;
      if (!still) await sleep(150);
      return still;
    });
    await ask(`${element}/click`, "POST", {});
  }

  async value(xpath: string): Promise<unknown> {
    return ask(`${await this.see(xpath)}/property/value`);
  }

  /** Chạy trong trang và đợi kết quả. `script` là thân của một hàm. */
  run(script: string, ...args: unknown[]): Promise<unknown> {
    return ask(`${this.session}/execute/sync`, "POST", { script, args });
  }

  /** Gọi thẳng một lệnh Rust từ trong trang, như mã lạ chen được vào trang sẽ làm. */
  invoke(command: string, args: object = {}): Promise<unknown> {
    return this.run(
      `return window.__TAURI_INTERNALS__.invoke(arguments[0], arguments[1])
        .then((ok) => ({ ok }), (error) => ({ refused: JSON.stringify(error) + String(error) }))`,
      command,
      args,
    );
  }

  close() {
    return ask(this.session, "DELETE");
  }
}
