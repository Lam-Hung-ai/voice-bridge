/** Ranh giới giữa các phần giao diện. Mỗi luật có mẫu đúng và mẫu sai trong tests/guardrails. */
module.exports = {
  forbidden: [
    { name: "no-circular", severity: "error", from: {}, to: { circular: true } },
    { name: "no-unresolvable", severity: "error", from: {}, to: { couldNotResolve: true } },
    {
      name: "shared-is-independent",
      comment: "shared không biết gì về tính năng hay app",
      severity: "error",
      from: { path: "^src/shared/" },
      to: { path: "^src/(features|app)/" },
    },
    {
      name: "features-not-to-app",
      severity: "error",
      from: { path: "^src/features/" },
      to: { path: "^src/app/" },
    },
    {
      name: "features-via-public-api",
      comment: "Tính năng khác chỉ được dùng qua index.ts của nó",
      severity: "error",
      from: { path: "^src/features/([^/]+)/" },
      to: { path: "^src/features/([^/]+)/", pathNot: "^src/features/($1/|[^/]+/index\\.ts$)" },
    },
    {
      name: "app-via-public-api",
      severity: "error",
      from: { path: "^src/(app/|(main|overlay)\\.tsx$)" },
      to: { path: "^src/features/", pathNot: "^src/features/[^/]+/index\\.ts$" },
    },
    {
      name: "tauri-only-in-ipc",
      comment: "Mọi lời gọi sang Rust đi qua src/shared/ipc, nơi có kiểm tra dữ liệu",
      severity: "error",
      from: {
        path: "^src/",
        pathNot: ["^src/shared/ipc/", "\\.test\\.tsx?$", "^src/test-setup\\.ts$"],
      },
      to: { path: "@tauri-apps/" },
    },
    {
      name: "no-test-code-in-production",
      severity: "error",
      from: { path: "^src/", pathNot: ["\\.test\\.tsx?$", "^src/test-setup\\.ts$"] },
      to: { path: ["\\.test\\.tsx?$", "^src/test-setup\\.ts$", "^tests/", "@testing-library/"] },
    },
  ],
  options: {
    tsConfig: { fileName: "tsconfig.app.json" },
    tsPreCompilationDeps: true,
    doNotFollow: { path: "node_modules" },
  },
};
