import * as z from "zod";
import { call } from "./client";

/** Theo thứ tự nên dùng, đo trên trang thật. Khớp với crates/core/src/sources.rs. */
export const SITES = ["claude", "grok", "chatgpt", "gemini"] as const;
export type Site = (typeof SITES)[number];

const browserSchema = z.enum(["chrome", "chromium", "brave", "edge"]);

export const sourceSchema = z.strictObject({
  site: z.enum(SITES),
  browser: browserSchema,
  /** Tên thư mục profile, không phải tên người dùng đặt. */
  profile: z.string(),
});

/** Một trang chat, trong một trình duyệt và một tài khoản. */
export type Source = z.infer<typeof sourceSchema>;

const browserChoicesSchema = z.array(
  z.strictObject({
    id: browserSchema,
    profiles: z.array(z.strictObject({ directory: z.string(), name: z.string() })),
  }),
);
export type Browser = z.infer<typeof browserChoicesSchema>[number];

export const browserChoices = () => call("browser_choices", browserChoicesSchema);

/** Đưa trang ra để đăng nhập; đăng nhập xong thì nó tự ẩn. */
export const showSource = (host: string) => call("show_source", z.null(), { host });
