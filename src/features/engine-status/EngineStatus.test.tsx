import { emit } from "@tauri-apps/api/event";
import { mockIPC } from "@tauri-apps/api/mocks";
import { act, render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
// Cùng các tệp mà bài thử Rust so với đúng thứ engine gửi.
import states from "../../../tests/contract/engine-state.json";
import views from "../../../tests/contract/engine-view.json";
import { messages, MessagesContext } from "../../shared/i18n";
import {
  engineStateSchema,
  engineViewSchema,
  type EngineState,
  type KeyStatus,
} from "../../shared/ipc/engine-view";
import { EngineStatus } from "./index";

const text = messages.vi;
const idle: EngineState = {
  extension: "connected",
  sources: [{ host: "claude.ai", status: "ready" }],
  recording: null,
  processing: null,
  lastTurn: null,
  talkKey: { shortcut: "F9", status: { kind: "ready" } },
  history: null,
  overlay: { kind: "hidden" },
};
const running = (change: Partial<EngineState>) => ({
  kind: "running",
  state: { ...idle, ...change },
});

/** Lệnh hỏi trạng thái trả về `reply()`; các lần đổi sau đó gửi bằng `change`. */
function show(reply: () => unknown) {
  mockIPC(reply, { shouldMockEvents: true });
  render(
    <MessagesContext value={text}>
      <EngineStatus />
    </MessagesContext>,
  );
}
const change = (view: unknown) => act(() => emit("engine-view", view));

test("đọc đúng mọi mẫu mà Rust gửi, không mất trường nào", () => {
  for (const state of states) expect(engineStateSchema.parse(state)).toEqual(state);
  for (const view of views) expect(engineViewSchema.parse(view)).toEqual(view);
});

test("hiện trạng thái lúc mở, rồi đổi theo sự kiện", async () => {
  show(() => running({}));
  expect(await screen.findByText(text.ready("F9"))).toBeVisible();

  await change(running({ recording: { turn: 1, elapsedMs: 40, level: 0.3, endsInMs: null } }));
  expect(screen.getByRole("status")).toHaveTextContent(text.listening);

  await change(running({ processing: { turn: 1 } }));
  expect(screen.getByRole("status")).toHaveTextContent(text.processing);
});

test("nói câu sau khi câu trước còn xử lý thì báo đang nghe", async () => {
  const recording = { turn: 2, elapsedMs: 0, level: 0, endsInMs: null };
  show(() => running({ recording, processing: { turn: 1 } }));
  expect(await screen.findByText(text.listening)).toBeVisible();
});

test("trạng thái cũ tới muộn không đè lên lần đổi mới hơn", async () => {
  let answer: (view: unknown) => void = () => undefined;
  show(() => new Promise((resolve) => (answer = resolve)));
  await act(async () => Promise.resolve());
  await change(running({}));
  await act(async () => {
    answer({ kind: "starting" });
    await Promise.resolve();
  });
  expect(screen.getByText(text.ready("F9"))).toBeVisible();
});

test.each<[EngineState["sources"][number]["status"], EngineState["extension"]]>([
  ["closed", "disconnected"],
  ["opening", "disconnected"],
  ["failing", "connected"],
])("trang %s, extension %s: vẫn nói được, không báo lỗi", async (status, extension) => {
  show(() => running({ extension, sources: [{ host: "claude.ai", status }] }));
  expect(await screen.findByText(text.ready("F9"))).toBeVisible();
  expect(screen.queryByRole("alert")).toBeNull();
  expect(screen.queryByText(text.openingPages) !== null).toBe(status === "opening");
});

test("chỉ có trang cần đăng nhập thì không bảo giữ phím", async () => {
  show(() => running({ sources: [{ host: "claude.ai", status: "needsSignIn" }] }));
  expect(await screen.findByRole("alert")).toHaveTextContent(text.noUsablePage);
  expect(screen.queryByText(text.ready("F9"))).toBeNull();
});

test.each([
  [{ kind: "stopped", code: "PORT_IN_USE" }, text.errors.PORT_IN_USE],
  [{ kind: "stopped", code: "MÃ_CỦA_BẢN_MỚI_HƠN" }, text.errors.INTERNAL],
  [
    running({
      extension: "disconnected",
      sources: [{ host: "claude.ai", status: "noExtension" }],
    }),
    text.extensionMissing,
  ],
  [running({ extension: "disconnected", sources: [] }), text.errors.EXTENSION_NOT_CONNECTED],
  [running({ extension: "outdated" }), text.errors.EXTENSION_OUTDATED],
  [running({ extension: "appOutdated" }), text.errors.APP_OUTDATED],
  [running({ extension: "needsConsent" }), text.errors.CONSENT_NEEDED],
  [running({ sources: [] }), text.errors.NO_CHAT_PAGE],
])("chưa nói được thì nói rõ vì sao: %j", async (view, reason) => {
  show(() => view);
  expect(await screen.findByRole("alert")).toHaveTextContent(reason);
});

test.each<[KeyStatus, string]>([
  [{ kind: "taken", by: "Ghi màn hình" }, text.talkKey.taken("F9", "Ghi màn hình")],
  [{ kind: "needsPermission" }, text.talkKey.needsPermission("F9")],
  [{ kind: "needsExtension" }, text.talkKey.needsExtension("F9")],
  [{ kind: "blocked" }, text.talkKey.blocked("F9")],
  [{ kind: "lost" }, text.talkKey.lost("F9")],
  [{ kind: "unsupported" }, text.talkKey.unsupported("F9")],
])("phím nói chưa dùng được thì nói rõ vì sao, không bảo giữ phím: %j", async (status, reason) => {
  show(() => running({ talkKey: { shortcut: "F9", status } }));
  expect(await screen.findByRole("alert")).toHaveTextContent(reason);
  expect(screen.queryByText(text.ready("F9"))).toBeNull();
});

test.each([
  [{ kind: "failed", code: "NO_SPEECH" } as const, text.errors.NO_SPEECH],
  [
    { kind: "succeeded", host: "claude.ai", characters: 91, maybeIncomplete: true } as const,
    `${text.inserted(91, "claude.ai")}, ${text.maybeIncomplete}`,
  ],
])("câu gần nhất ra sao: %j", async (outcome, shown) => {
  show(() => running({ lastTurn: { turn: 1, outcome } }));
  expect(await screen.findByText(`${text.lastTurn}: ${shown}`)).toBeVisible();
});

test.each([
  ["thiếu trường", () => ({ kind: "running" })],
  ["trạng thái lạ", () => running({ extension: "???" as "connected" })],
  ["bị từ chối", () => Promise.reject(new Error("engine_view not allowed on window"))],
])("dữ liệu sai hợp đồng (%s) thành lỗi chung, không lộ chi tiết", async (_, reply) => {
  show(reply);
  expect(await screen.findByRole("alert")).toHaveTextContent(text.errors.INTERNAL);
});
