import { defineConfig } from "vitest/config";

// Ứng dụng đã dựng, cửa sổ thật: chậm và cần WebKitWebDriver, nên tách khỏi `pnpm test`.
export default defineConfig({
  test: {
    include: ["tests/native/*.test.ts"],
    testTimeout: 60_000,
    hookTimeout: 30_000,
    fileParallelism: false,
  },
});
