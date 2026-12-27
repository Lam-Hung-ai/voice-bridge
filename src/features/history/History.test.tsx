import { emit } from "@tauri-apps/api/event";
import { mockIPC } from "@tauri-apps/api/mocks";
import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
// Cùng tệp mà bài thử Rust so với đúng thứ engine gửi.
import sample from "../../../tests/contract/history-page.json";
import { messages, MessagesContext } from "../../shared/i18n";
import type { EngineState, HistoryState } from "../../shared/ipc/engine-view";
import { historyPageSchema, merge, type Entry, type HistoryPage } from "./entries";
import { History } from "./index";

const text = messages.vi;
const idle: EngineState = {
  extension: "connected",
  sources: [],
  recording: null,
  processing: null,
  lastTurn: null,
  talkKey: null,
  history: null,
  overlay: { kind: "hidden" },
};
const running = (history: Partial<HistoryState> | null) => ({
  kind: "running",
  state: {
    ...idle,
    history: history && { keep: "fourteenDays", failing: false, revision: 0, ...history },
  },
});
const change = (view: unknown) => act(() => emit("engine-view", view));

const NOW = Date.now(); // một lần thôi: gọi hai lần thì hai câu giống nhau có thể lệch 1 ms
const spoken = (id: number, words: string): Entry => ({
  id,
  at: NOW,
  audioSeconds: 2,
  kind: "spoken",
  text: words,
  host: "claude.ai",
  maybeIncomplete: false,
});
const failed = (id: number): Entry => ({
  id,
  at: NOW,
  audioSeconds: 2,
  kind: "failed",
  code: "PAGE_NOT_READY",
});

interface Rust {
  view?: unknown;
  /** Kho lịch sử giả, mới nhất trước. */
  entries?: Entry[];
  perPage?: number;
  retry?: (id: number) => unknown;
}

/** Trả về những lệnh giao diện đã gọi về lịch sử. */
function show({ view = running({}), entries = [], perPage = 50, retry }: Rust = {}) {
  const asked: unknown[] = [];
  mockIPC(
    (command, args) => {
      if (command === "engine_view") return view;
      asked.push([command, args]);
      const { before, entry } = args as { before?: number; entry: number };
      if (command === "retry_entry") return retry?.(entry) ?? null;
      const rest = entries.filter((e) => before === undefined || e.id < before);
      return { entries: rest.slice(0, perPage), more: rest.length > perPage };
    },
    { shouldMockEvents: true },
  );
  render(
    <MessagesContext value={text}>
      <History />
    </MessagesContext>,
  );
  return asked;
}
const words = () => screen.getAllByRole("listitem").map((row) => row.textContent);
const button = (row: HTMLElement, name: string) => within(row).getByRole("button", { name });

test("đọc đúng mẫu mà Rust gửi, và hiện đủ bốn loại", async () => {
  expect(historyPageSchema.parse(sample)).toEqual(sample);
  show({ entries: historyPageSchema.parse(sample).entries });
  const rows = await screen.findAllByRole("listitem");
  const [said, broken, unfinished, draft] = rows as [
    HTMLElement,
    HTMLElement,
    HTMLElement,
    HTMLElement,
  ];
  expect(said).toHaveTextContent("Chiều nay ba giờ họp nhé");
  expect(button(said, text.history.copy)).toBeEnabled();
  expect(broken).toHaveTextContent(text.errors.PAGE_NOT_READY);
  expect(button(broken, text.history.retry)).toBeEnabled();
  expect(within(broken).queryByRole("button", { name: text.history.copy })).toBeNull();
  expect(unfinished).toHaveTextContent(text.history.seconds(12));
  expect(button(unfinished, text.history.recover)).toBeEnabled();
  expect(draft).toHaveTextContent(text.history.draft("Grok"));
  expect(within(draft).getAllByRole("button")).toHaveLength(1); // không có bản thu thì chỉ chép được
});

test("câu vừa nói hiện ra ngay, không phải mở lại cửa sổ", async () => {
  const entries = [spoken(1, "câu một")];
  show({ entries });
  await screen.findByText("câu một");
  entries.unshift(spoken(2, "câu hai"));
  await change(running({ revision: 1 }));
  await screen.findByText("câu hai");
  expect(screen.getAllByRole("listitem")).toHaveLength(2);
});

test("sao chép đúng chữ của câu đó", async () => {
  const user = userEvent.setup();
  show({ entries: [spoken(2, "câu hai"), spoken(1, "câu một")] });
  const rows = await screen.findAllByRole("listitem");
  await user.click(button(rows[1] as HTMLElement, text.history.copy));
  expect(await navigator.clipboard.readText()).toBe("câu một");
  expect(button(rows[1] as HTMLElement, text.history.copied)).toBeVisible();
  expect(button(rows[0] as HTMLElement, text.history.copy)).toBeVisible();
});

test("thử lại: báo đang làm, rồi hiện chữ mới", async () => {
  const user = userEvent.setup();
  const entries: Entry[] = [failed(7)];
  let done: (value: null) => void = () => undefined;
  const asked = show({
    entries,
    retry: () => new Promise((resolve) => (done = resolve)),
  });
  await user.click(await screen.findByRole("button", { name: text.history.retry }));
  expect(screen.getByRole("button", { name: text.history.retrying })).toBeDisabled();
  expect(asked).toContainEqual(["retry_entry", { entry: 7 }]);
  entries[0] = spoken(7, "lần này thì được");
  await act(async () => {
    done(null);
    await Promise.resolve();
  });
  expect(await screen.findByText("lần này thì được")).toBeVisible();
  expect(screen.queryByText(text.errors.PAGE_NOT_READY)).toBeNull();
});

test("thử lại mà hỏng thì nói vì sao, và chữ cũ còn nguyên", async () => {
  const user = userEvent.setup();
  show({
    entries: [spoken(7, "chữ cũ")],
    retry: () => {
      throw Object.assign(new Error("Rust từ chối"), { code: "NO_CHAT_PAGE" });
    },
  });
  await user.click(await screen.findByRole("button", { name: text.history.retry }));
  expect(await screen.findByRole("alert")).toHaveTextContent(text.errors.NO_CHAT_PAGE);
  expect(screen.getByText("chữ cũ")).toBeVisible();
  expect(button(screen.getByRole("listitem"), text.history.retry)).toBeEnabled();
});

test("xem câu cũ hơn, và có câu mới thì không bị kéo về đầu", async () => {
  const user = userEvent.setup();
  const entries = [5, 4, 3, 2, 1].map((id) => spoken(id, `câu ${String(id)}.`));
  show({ entries, perPage: 2 });
  await user.click(await screen.findByRole("button", { name: text.history.more }));
  await screen.findByText("câu 3.");
  await user.click(screen.getByRole("button", { name: text.history.more }));
  await screen.findByText("câu 1.");
  expect(screen.queryByRole("button", { name: text.history.more })).toBeNull();

  entries.unshift(spoken(6, "câu 6."));
  await change(running({ revision: 1 }));
  await screen.findByText("câu 6.");
  expect(words()).toHaveLength(6);
});

test("tắt lịch sử thì nói rõ, và không hỏi kho", async () => {
  const asked = show({ view: running({ keep: "nothing" }) });
  expect(await screen.findByText(text.history.keeping.nothing)).toBeVisible();
  expect(asked).toEqual([]);
});

test("không ghi được thì báo cho tới khi ghi lại được", async () => {
  show({ view: running({ failing: true }) });
  expect(await screen.findByRole("alert")).toHaveTextContent(text.history.failing);
  await change(running({}));
  expect(screen.queryByRole("alert")).toBeNull();
  expect(await screen.findByText(text.history.empty)).toBeVisible();
});

test("engine không giữ lịch sử thì không hiện mục này", async () => {
  show();
  await screen.findByRole("heading", { name: text.history.title });
  await change(running(null));
  expect(screen.queryByRole("heading", { name: text.history.title })).toBeNull();
});

test("ghép trang mới vào danh sách đang xem", () => {
  const ids = (page: HistoryPage) => page.entries.map((entry) => entry.id);
  const page = (list: number[], more: boolean): HistoryPage => ({
    entries: list.map((id) => spoken(id, "")),
    more,
  });
  const old = page([9, 8, 7, 6, 5, 4], true);
  expect(ids(merge(old, page([10, 9, 7], true)))).toEqual([10, 9, 7, 6, 5, 4]); // 8 đã bị xóa
  expect(ids(merge(old, page([3, 2], false), 4))).toEqual([9, 8, 7, 6, 5, 4, 3, 2]);
  expect(ids(merge(old, page([6, 5], true), 7))).toEqual([9, 8, 7, 6, 5, 4]);
  expect(merge(old, page([9], false))).toEqual(page([9], false)); // các câu cũ đều quá hạn
  expect(ids(merge(old, page([], false)))).toEqual([]);
  expect(merge(old, page([10, 9], true)).more).toBe(true);
  expect(merge(old, page([3], false), 4).more).toBe(false);
});
