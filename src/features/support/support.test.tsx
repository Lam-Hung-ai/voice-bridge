import { emit } from "@tauri-apps/api/event";
import { mockIPC } from "@tauri-apps/api/mocks";
import { act, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
import { messages, MessagesContext } from "../../shared/i18n";
import type { ErrorCode } from "../../shared/ipc/error-codes";
import { NewVersion, ReportProblem } from "./index";

const text = messages.vi;
const REPORT = "Voice bridge 0.1.0\nOmarchy x86_64\n\nnhật ký";

/** Rust giả. Trả về những trang đã được mở. */
function show({ version = null, refuse }: { version?: string | null; refuse?: ErrorCode } = {}) {
  const opened: unknown[] = [];
  mockIPC(
    (command, args) => {
      if (command === "new_version") return version;
      if (refuse) throw Object.assign(new Error("Rust từ chối"), { code: refuse });
      if (command === "problem_report") return REPORT;
      opened.push([command, args]);
      return null;
    },
    { shouldMockEvents: true },
  );
  render(
    <MessagesContext value={text}>
      <NewVersion />
      <ReportProblem />
    </MessagesContext>,
  );
  return opened;
}

test("có bản mới thì báo và dẫn tới trang tải, tắt báo thì ẩn ngay", async () => {
  const user = userEvent.setup();
  const opened = show({ version: "0.3.0" });
  expect(await screen.findByText(text.support.newVersion("0.3.0"))).toBeVisible();
  await user.click(screen.getByRole("button", { name: text.support.getIt }));
  expect(opened).toEqual([["open_page", { page: "newVersion" }]]);
  await act(() => emit("new-version", null));
  expect(screen.queryByText(text.support.newVersion("0.3.0"))).toBeNull();
});

test("chưa có bản mới thì không hiện gì", async () => {
  show();
  await screen.findByRole("button", { name: text.support.prepare });
  expect(screen.queryByRole("button", { name: text.support.getIt })).toBeNull();
});

test("báo lỗi: cho đọc hết trước, bấm gửi mới chép và mở trang", async () => {
  const user = userEvent.setup();
  const opened = show();
  await user.click(screen.getByRole("button", { name: text.support.prepare }));
  expect(await screen.findByRole("textbox", { name: text.support.contents })).toHaveValue(REPORT);
  expect(screen.getByText(text.support.readFirst)).toBeVisible();
  expect(opened).toEqual([]);

  await user.click(screen.getByRole("button", { name: text.support.copyAndOpen }));
  expect(await screen.findByText(text.support.pasteThere)).toBeVisible();
  await expect(navigator.clipboard.readText()).resolves.toBe(REPORT);
  expect(opened).toEqual([["open_page", { page: "reportProblem" }]]);

  await user.click(screen.getByRole("button", { name: text.support.close }));
  expect(screen.queryByRole("textbox")).toBeNull();
});

test("không soạn được báo cáo thì nói rõ", async () => {
  const user = userEvent.setup();
  show({ refuse: "INTERNAL" });
  await user.click(screen.getByRole("button", { name: text.support.prepare }));
  expect(await screen.findByRole("alert")).toHaveTextContent(text.errors.INTERNAL);
});
