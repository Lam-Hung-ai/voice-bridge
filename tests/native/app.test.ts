import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, expect, test } from "vitest";
import { messages } from "../../src/shared/i18n/messages";
import { Machine } from "./driver";

const { vi, en } = messages;
const SET_UP = {
  language: "vi",
  agreedTo: 1,
  sources: [{ site: "claude", browser: "chromium", profile: "Default" }],
};

let machine: Machine | undefined;
afterEach(() => {
  machine?.stop();
  machine = undefined;
});

const title = (name: string) => `//h2[normalize-space()="${name}"]`;
const button = (name: string) => `//button[normalize-space()="${name}"]`;
const list = (name: string) => `//button[@role="combobox" and @aria-label="${name}"]`;
const item = (name: string) => `//*[@role="option" and normalize-space()="${name}"]`;
const tab = (name: string) => `//button[@role="tab" and normalize-space()="${name}"]`;

test("lần đầu: phải đồng ý mới vào được, và lần sau không hỏi lại", async () => {
  machine = await Machine.start({ language: "vi" });
  let app = await machine.open();
  await app.see(title(vi.welcome.title));
  expect(await app.has(title(vi.settings.title))).toBe(false);
  expect(machine.settings()).not.toHaveProperty("agreedTo", 1);

  if (await app.has(button(vi.welcome.agree))) {
    await app.click(button(vi.welcome.agree));
    await app.see(tab(vi.tabs.settings));
    expect(machine.settings()).toHaveProperty("agreedTo", 1);
    await app.close();
    app = await machine.open();
    await app.see(tab(vi.tabs.settings));
  } else {
    // Máy không có trình duyệt nào ta dùng được: nói rõ, thay vì cho bấm một nút vô ích.
    await app.see(`//p[normalize-space()="${vi.welcome.noBrowser}"]`);
  }
  await app.close();
});

test("đổi cài đặt trong cửa sổ thật thì còn nguyên sau khi mở lại", async () => {
  machine = await Machine.start(SET_UP);
  let app = await machine.open();
  await app.click(tab(vi.tabs.settings));
  await app.run(`window.__violations = [];
    addEventListener("securitypolicyviolation", (event) => window.__violations.push(event.violatedDirective), true);`);
  await app.click(list(vi.settings.language));
  await app.click(item(en.settings.languages.en));
  expect(await app.run("return window.__violations")).toEqual([]);
  await app.see(list(en.settings.language));
  expect(machine.settings()).toMatchObject({ language: "en", sources: SET_UP.sources });
  await app.close();

  app = await machine.open();
  await app.click(tab(en.tabs.settings));
  await app.see(list(en.settings.language));
  await app.close();
});

test("quyền và CSP có hiệu lực trong bản đã dựng", async () => {
  machine = await Machine.start(SET_UP);
  const app = await machine.open();
  expect(await app.invoke("preferences")).toHaveProperty("ok.setUp", true);
  expect(await app.invoke("open_page", { page: "https://example.com" })).toHaveProperty("refused");
  const reached = await app.run(`
    const tries = [() => fetch("https://example.com"), () => eval("1")];
    return Promise.allSettled(tries.map((attempt) => Promise.resolve().then(attempt)))
      .then((done) => done.map((result) => result.status));
  `);
  expect(reached).toEqual(["rejected", "rejected"]);

  // Logo là tệp riêng của ứng dụng; bị nhúng thành `data:` thì CSP chặn và ảnh trống.
  await expect
    .poll(() =>
      app.run(
        "return document.images.length > 1 && [...document.images].every((image) => image.naturalWidth > 0)",
      ),
    )
    .toBe(true);

  await app.show("overlay");
  expect(await app.invoke("engine_view")).toHaveProperty("ok.kind");
  for (const command of ["preferences", "change_preferences", "history_page", "quit"]) {
    expect(await app.invoke(command), command).toHaveProperty(
      "refused",
      expect.stringContaining("not allowed"),
    );
  }
  await app.close();
});

/** Ảnh PNG 64×64 một màu (216, 27, 96). */
const SQUARE =
  "iVBORw0KGgoAAAANSUhEUgAAAEAAAABACAIAAAAlC+aJAAAAT0lEQVR42u3PQQkAAAgEsOthOWMbxwi+hcEKLFP9WgQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQELgulpTE825iKrgAAAABJRU5ErkJggg==";

/** Một Chromium giả với một profile có ảnh và một profile chỉ có màu. Không đụng gì tới trình duyệt thật. */
function fakeChromium(home: string) {
  mkdirSync(join(home, "bin"));
  writeFileSync(join(home, "bin", "chromium"), "");
  const data = join(home, ".config", "chromium");
  mkdirSync(join(data, "Default"), { recursive: true });
  writeFileSync(join(data, "Default", "picture.png"), Buffer.from(SQUARE, "base64"));
  const info_cache = {
    Default: { name: "Thử", gaia_picture_file_name: "picture.png", is_using_default_avatar: true },
    "Profile 1": {
      name: "Việc",
      default_avatar_fill_color: -1,
      default_avatar_stroke_color: -16743049,
    },
  };
  writeFileSync(join(data, "Local State"), JSON.stringify({ profile: { info_cache } }));
}

test("ảnh đại diện của profile đi từ đĩa lên cửa sổ thật mà không nới CSP", async () => {
  machine = await Machine.start(SET_UP, fakeChromium);
  const app = await machine.open();
  await expect
    .poll(() =>
      app.run(`const canvas = document.querySelector(".select .avatar canvas:not([hidden])");
        const middle = canvas && canvas.width / 2;
        return canvas && [...canvas.getContext("2d").getImageData(middle, middle, 1, 1).data];`),
    )
    .toEqual([216, 27, 96, 255]);
  await app.close();
});

test("báo cáo lỗi có đủ thông tin mà không lộ người dùng là ai", async () => {
  machine = await Machine.start({
    ...SET_UP,
    microphone: { id: "tai-nghe", name: "Tai nghe Hùng" },
  });
  const app = await machine.open();
  await app.click(tab(vi.tabs.settings));
  await app.click(button(vi.support.prepare));
  const text = await app.value(`//textarea[@aria-label="${vi.support.contents}"]`);
  expect(text).toMatch(/^Voice bridge \d+\.\d+\.\d+\n/);
  expect(text).toContain("claude.ai in Chromium");
  expect(text).toContain("engine sẵn sàng");
  for (const secret of ["nguoi-dung-thu", "voice-bridge-native-", "Hùng", "tai-nghe"]) {
    expect(text).not.toContain(secret);
  }
  await app.close();
});

test("nút thoát tắt hẳn ứng dụng", async () => {
  const running = (machine = await Machine.start(SET_UP));
  const app = await running.open();
  await app.click(tab(vi.tabs.settings));
  await app.see(button(vi.settings.quit));
  expect(await running.isRunning()).toBe(true);
  await app.click(button(vi.settings.quit)).catch(() => undefined); // ứng dụng tắt trước khi kịp trả lời
  await expect.poll(() => running.isRunning(), { timeout: 5000 }).toBe(false);
});
