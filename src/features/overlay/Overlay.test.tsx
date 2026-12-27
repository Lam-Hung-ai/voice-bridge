import { emit } from "@tauri-apps/api/event";
import { mockIPC } from "@tauri-apps/api/mocks";
import { act, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import views from "../../../tests/contract/engine-view.json";
import { messages, MessagesContext } from "../../shared/i18n";
import type { EngineState, OverlayState } from "../../shared/ipc/engine-view";
import { Overlay } from "./index";

const text = messages.vi;
const state = (overlay: OverlayState, change: Partial<EngineState> = {}) => ({
  kind: "running",
  state: {
    extension: "connected",
    sources: [],
    recording: null,
    processing: null,
    lastTurn: null,
    talkKey: null,
    history: null,
    overlay,
    ...change,
  },
});
const listening = (level: number, change = {}, handsFree = false) =>
  state(
    { kind: "listening", handsFree },
    { recording: { turn: 1, elapsedMs: 0, level, endsInMs: null, ...change } },
  );

/** Trả về những việc giao diện đã nhờ Rust làm. */
function show(view: unknown) {
  const asked: unknown[] = [];
  mockIPC(
    (command, args) => {
      if (command === "engine_view") return view;
      asked.push([command, args]);
      return null;
    },
    { shouldMockEvents: true },
  );
  render(
    <MessagesContext value={text}>
      <Overlay />
    </MessagesContext>,
  );
  return asked;
}
const change = (view: unknown) => act(() => emit("engine-view", view));
const heights = () =>
  Array.from(screen.getByRole("img").children, (bar) => (bar as HTMLElement).style.height);

test("sóng chỉ nhảy khi micro thật sự có tiếng", async () => {
  show(listening(0));
  await screen.findByRole("img", { name: text.listening });
  const flat = heights();
  expect(new Set(flat).size).toBe(1);

  await change(listening(0.8));
  await change(listening(0.4));
  const moving = heights();
  expect(moving.slice(0, -2)).toEqual(flat.slice(0, -2));
  expect(parseInt(moving.at(-2) ?? "")).toBeGreaterThan(parseInt(moving.at(-1) ?? ""));
  expect(parseInt(moving.at(-1) ?? "")).toBeGreaterThan(parseInt(flat[0] ?? ""));

  await change(state({ kind: "hidden" }));
  await change(listening(0));
  expect(heights(), "câu sau không giữ lại sóng của câu trước").toEqual(flat);
});

test("đồng hồ chạy theo engine, và phút cuối thì đếm ngược", async () => {
  show(listening(0, { elapsedMs: 67_900 }));
  expect(await screen.findByText("1:07")).toBeVisible();
  await change(listening(0, { elapsedMs: 555_000, endsInMs: 44_100 }));
  expect(screen.getByText(text.overlay.endsIn(45))).toBeVisible();
});

test("giữ phím thì không có nút; nói rảnh tay thì có hủy và xong", async () => {
  const asked = show(listening(0));
  await screen.findByRole("img");
  expect(screen.queryAllByRole("button")).toEqual([]);

  await change(listening(0, {}, true));
  await userEvent.click(screen.getByRole("button", { name: text.overlay.cancel }));
  await userEvent.click(screen.getByRole("button", { name: text.overlay.finish }));
  expect(asked).toEqual([
    ["talk", { action: "cancel" }],
    ["talk", { action: "finish" }],
  ]);
});

test.each<[OverlayState, string, string]>([
  [{ kind: "cancelled" }, text.overlay.cancelled, text.overlay.undo],
  [{ kind: "interrupted" }, text.overlay.interrupted, text.overlay.recover],
  [
    { kind: "failed", code: "PAGE_NOT_RESPONDING", canRetry: true },
    text.errors.PAGE_NOT_RESPONDING,
    text.overlay.retry,
  ],
])("lấy lại câu vừa nói mà không phải nói lại: %j", async (overlay, shown, button) => {
  const asked = show(state(overlay));
  expect(await screen.findByText(shown)).toBeVisible();
  await userEvent.click(screen.getByRole("button", { name: button }));
  expect(asked).toEqual([["talk", { action: "again" }]]);
});

test("chưa muốn khôi phục thì gạt câu hỏi đi được", async () => {
  const asked = show(state({ kind: "interrupted" }));
  await userEvent.click(await screen.findByRole("button", { name: text.overlay.later }));
  expect(asked).toEqual([["talk", { action: "cancel" }]]);
});

test.each<[OverlayState, string]>([
  [{ kind: "processing" }, text.processing],
  [{ kind: "openingPage", host: "claude.ai" }, text.overlay.opening("Claude")],
  [{ kind: "failed", code: "NO_CHAT_PAGE", canRetry: false }, text.errors.NO_CHAT_PAGE],
  [{ kind: "notice", notice: "copied" }, text.overlay.notice.copied],
  [{ kind: "notice", notice: "notSaved" }, text.overlay.notice.notSaved],
])("chỉ báo, không có gì để bấm: %j", async (overlay, shown) => {
  show(state(overlay));
  expect(await screen.findByText(shown)).toBeVisible();
  expect(screen.queryAllByRole("button")).toEqual([]);
});

test.each([
  ["đang ẩn", state({ kind: "hidden" })],
  ["engine chưa chạy", views[0]],
  ["engine dừng", views[2]],
  ["dữ liệu lạ", { kind: "running", state: {} }],
])("%s thì không vẽ gì", async (_, view) => {
  show(view);
  await act(async () => Promise.resolve());
  expect(document.querySelector(".pill")).toBeNull();
});
