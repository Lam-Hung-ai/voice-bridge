import { mockIPC } from "@tauri-apps/api/mocks";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test } from "vitest";
// Cùng tệp mà bài thử Rust so với kết quả thật của lệnh server_status.
import contract from "../../../tests/contract/server-status.json";
import { ServerStatusPanel } from "./index";

const reply = (value: unknown) => {
  mockIPC(() => value);
};
const reject = (error: unknown) => {
  mockIPC(() => {
    throw error;
  });
};

test("hiện từng trang và trạng thái của nó, theo đúng dữ liệu Rust gửi", async () => {
  reply(contract);
  render(<ServerStatusPanel />);
  expect(await screen.findByText("Đang chuyển thành chữ")).toBeVisible();
  const rows = screen.getAllByRole("listitem").map((li) => li.textContent);
  expect(rows).toEqual(["claude.aiSẵn sàng", "grok.comKhông thấy nút đọc chính tả"]);
});

test("đang thu thì báo đang nghe, kể cả khi câu trước còn xử lý", async () => {
  reply({ ...contract, recording: true });
  render(<ServerStatusPanel />);
  expect(await screen.findByText("Đang nghe")).toBeVisible();
});

test("tiện ích chưa kết nối thì báo, không hiện danh sách trang", async () => {
  reply({ ...contract, extensionConnected: false });
  render(<ServerStatusPanel />);
  expect(await screen.findByRole("alert")).toHaveTextContent("Tiện ích Chrome chưa kết nối");
  expect(screen.queryByRole("list")).toBeNull();
});

test("chưa mở trang nào thì nói rõ", async () => {
  reply({ ...contract, sources: [] });
  render(<ServerStatusPanel />);
  expect(await screen.findByText("Chưa mở trang chat nào")).toBeVisible();
});

test("server chưa chạy thì báo lỗi, bấm kiểm tra lại thì hiện được", async () => {
  reject({ code: "SERVER_NOT_RUNNING", message: "Server chưa chạy. Mở bằng ./start.sh" });
  render(<ServerStatusPanel />);
  expect(await screen.findByRole("alert")).toHaveTextContent("Server chưa chạy");

  reply(contract);
  await userEvent.click(screen.getByRole("button", { name: "Kiểm tra lại" }));
  expect(await screen.findByText("claude.ai")).toBeVisible();
  expect(screen.queryByRole("alert")).toBeNull();
});

test.each([
  ["thiếu trường", () => reply({ extensionConnected: true })],
  ["trạng thái lạ", () => reply({ ...contract, sources: [{ host: "x", state: "???" }] })],
  ["lỗi không đúng dạng", () => reject("server_status not allowed on window")],
])("dữ liệu sai hợp đồng (%s) thành lỗi chung, không lộ chi tiết", async (_, arrange) => {
  arrange();
  render(<ServerStatusPanel />);
  expect(await screen.findByRole("alert")).toHaveTextContent(/^Ứng dụng gặp lỗi bên trong$/);
});
