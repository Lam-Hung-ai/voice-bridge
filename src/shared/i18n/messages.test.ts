import { expect, test } from "vitest";
import codes from "../../../tests/contract/error-codes.json";
import { ERROR_CODES } from "../ipc/error-codes";
import { messages } from "./messages";

const flat = (table: object, prefix = ""): [string, unknown][] =>
  Object.entries(table).flatMap(([key, value]: [string, unknown]) =>
    typeof value === "object" && value !== null
      ? flat(value, `${prefix}${key}.`)
      : [[prefix + key, value]],
  );

test("giao diện biết đúng những mã lỗi mà Rust có", () => {
  expect(ERROR_CODES).toEqual(codes);
});

test("hai ngôn ngữ có cùng các câu, không câu nào trống", () => {
  const [en, vi] = [flat(messages.en), flat(messages.vi)];
  expect(vi.map(([key]) => key)).toEqual(en.map(([key]) => key));
  for (const [key, text] of [...en, ...vi]) expect(text, key).toBeTruthy();
});

test("mã lỗi nào cũng có câu", () => {
  for (const table of Object.values(messages)) {
    expect(Object.keys(table.errors)).toEqual(codes);
  }
});
