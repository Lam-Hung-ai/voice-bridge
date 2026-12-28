import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

export default defineConfig({
  plugins: [react()],
  build: { rolldownOptions: { input: ["index.html", "overlay.html"] } }, // mỗi cửa sổ một tệp
  clearScreen: false, // không xóa lỗi Rust khỏi màn hình
  server: {
    port: 1420, // phải khớp devUrl trong tauri.conf.json
    strictPort: true,
    watch: { ignored: ["**/src-tauri/**", "**/target/**"] },
  },
  test: {
    projects: [
      {
        extends: true,
        test: {
          name: "ui",
          environment: "jsdom",
          include: ["src/**/*.test.{ts,tsx}"],
          setupFiles: ["src/test-setup.ts"],
        },
      },
      {
        test: { name: "guardrails", include: ["tests/guardrails/*.test.ts"], testTimeout: 60_000 },
      },
      { test: { name: "extension", include: ["tests/extension/*.test.ts"] } },
    ],
  },
});
