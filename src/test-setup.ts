import "@testing-library/jest-dom/vitest";
import { clearMocks } from "@tauri-apps/api/mocks";
import { cleanup } from "@testing-library/react";
import { afterEach } from "vitest";

afterEach(async () => {
  cleanup();
  // Thôi nghe sự kiện là bất đồng bộ; đợi nó xong rồi mới bỏ phần giả lập.
  await new Promise((done) => setTimeout(done));
  clearMocks();
});
