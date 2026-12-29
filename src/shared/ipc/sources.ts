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

const color = z.string().regex(/^#[0-9a-f]{6}$/);

const profileSchema = z.strictObject({
  /** Tên thư mục, không phải tên người dùng đặt. */
  directory: z.string(),
  name: z.string(),
  colors: z.strictObject({ background: color, text: color }).nullable(),
  hasPicture: z.boolean(),
});
export type Profile = z.infer<typeof profileSchema>;

const browserChoicesSchema = z.array(
  z.strictObject({ id: browserSchema, profiles: z.array(profileSchema) }),
);
export type Browser = z.infer<typeof browserChoicesSchema>[number];

export const browserChoices = () => call("browser_choices", browserChoicesSchema);

/** Ảnh đại diện (PNG) của một profile. Rỗng là không có. */
export const profilePicture = (browser: Browser["id"], profile: string) =>
  call("profile_picture", z.instanceof(ArrayBuffer), { browser, profile });

/** Cho phép lại micro của một trang mà trình duyệt đang chặn. Chỉ gọi khi người dùng bấm. */
export const unblockMicrophone = (host: string) => call("unblock_microphone", z.null(), { host });

/** Đưa trang ra để đăng nhập; đăng nhập xong thì nó tự ẩn. */
export const showSource = (host: string) => call("show_source", z.null(), { host });
