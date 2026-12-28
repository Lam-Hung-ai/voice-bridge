/** Bài thử cho chính các luật kiểm tra: mẫu sai phải bị bắt đúng luật, mẫu đúng phải qua. */
import { execFile } from "node:child_process";
import path from "node:path";
import { promisify } from "node:util";
import { ESLint } from "eslint";
import { expect, test } from "vitest";

const root = path.resolve(import.meta.dirname, "../..");
const fixtures = path.join(import.meta.dirname, "fixtures");

type Violation = { from: string; rule: { name: string } };

test("ranh giới kiến trúc", async () => {
  // Gọi thẳng bằng Node: `.bin/depcruise` là kịch bản shell, Windows không chạy được nó.
  const depcruise = path.join(root, "node_modules/dependency-cruiser/bin/dependency-cruiser.mjs");
  const args = [
    depcruise,
    "--config",
    path.join(root, ".dependency-cruiser.cjs"),
    "--output-type",
    "json",
  ];
  const { stdout } = await promisify(execFile)(process.execPath, [...args, "src"], {
    cwd: fixtures,
    maxBuffer: 1 << 25,
  });
  const { summary } = JSON.parse(stdout) as { summary: { violations: Violation[] } };
  const found = summary.violations.map((v) => `${v.from.replace("src/", "")}: ${v.rule.name}`);
  expect(found.sort()).toEqual([
    "app/bad-deep-import.ts: app-via-public-api",
    "features/b/bad-deep-import.ts: features-via-public-api",
    "features/b/bad-imports-app.ts: features-not-to-app",
    "features/b/bad-missing.ts: no-unresolvable",
    "features/b/bad-raw-tauri.ts: tauri-only-in-ipc",
    "features/b/bad-type-cycle-1.ts: no-circular", // mỗi vòng chỉ báo một lần
    "features/b/bad-uses-test-code.ts: no-test-code-in-production",
    "shared/ui/bad-imports-feature.ts: shared-is-independent",
  ]);
});

test("ESLint", async () => {
  const eslint = new ESLint({
    cwd: fixtures,
    overrideConfigFile: path.join(root, "eslint.config.mjs"),
  });
  const results = await eslint.lintFiles(["src/app/*.{ts,tsx}"]);
  const found = Object.fromEntries(
    results.map((r) => [
      path.basename(r.filePath),
      [...new Set(r.messages.map((m) => m.ruleId))].sort(),
    ]),
  );
  expect(found).toEqual({
    "app.ts": [],
    "bad-async.ts": [
      "@typescript-eslint/no-floating-promises",
      "@typescript-eslint/no-misused-promises",
    ],
    "bad-deep-import.ts": [],
    "bad-react.tsx": [
      "jsx-a11y/alt-text",
      "jsx-a11y/click-events-have-key-events",
      "jsx-a11y/no-static-element-interactions",
      "react-hooks/exhaustive-deps",
      "react-hooks/rules-of-hooks",
    ],
    "bad-types.ts": [
      "@typescript-eslint/no-explicit-any",
      "@typescript-eslint/no-non-null-assertion",
      "@typescript-eslint/switch-exhaustiveness-check",
    ],
    "good.tsx": [],
  });
});
