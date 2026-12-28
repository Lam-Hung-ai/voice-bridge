import * as z from "zod";
import { call, follow } from "./client";
import { sourceSchema, type Source } from "./sources";

const microphoneSchema = z.strictObject({ id: z.string(), name: z.string() });
export type Microphone = z.infer<typeof microphoneSchema>;

/** Tắt hẳn ứng dụng. Đóng cửa sổ thì nó vẫn chạy ngầm. */
export const quit = () => call("quit", z.null());

/** Các micro đang cắm. */
export const microphones = () => call("microphones", z.array(microphoneSchema));

// Khớp với src-tauri/src/preferences.rs; bài thử của Rust so đúng các trường này.
export const preferencesSchema = z.strictObject({
  language: z.enum(["system", "vi", "en"]),
  talkKey: z.string(),
  /** `null`: micro mặc định của hệ thống. Micro đã chọn có thể đang rút ra. */
  microphone: microphoneSchema.nullable(),
  overlayPosition: z.enum(["bottom", "top"]),
  keepHistory: z.enum(["nothing", "oneDay", "fourteenDays", "forever"]),
  checkForUpdates: z.boolean(),
  /** Nguồn chính đứng đầu. */
  sources: z.array(sourceSchema),
  /** Đã đọc màn hình đầu, đồng ý, và chọn nguồn. */
  setUp: z.boolean(),
  startAtLogin: z.boolean(),
});

export type Preferences = z.infer<typeof preferencesSchema>;

type Setting = Exclude<keyof Preferences, "setUp" | "microphone">;

/** Tên và giá trị của đúng một mục. `microphone`: chỉ ID. `setUp`: đồng ý, kèm các nguồn đầu tiên. */
export type Change =
  | { [Kind in Setting]: { kind: Kind; value: Preferences[Kind] } }[Setting]
  | { kind: "microphone"; value: string | null }
  | { kind: "setUp"; value: Source[] };

export const followPreferences = (
  onPreferences: (preferences: Preferences) => void,
  onError: (error: unknown) => void,
) =>
  follow(
    { command: "preferences", event: "preferences", schema: preferencesSchema },
    onPreferences,
    onError,
  );

/** Xong là đã ghi vào tệp. Giá trị mới tới qua {@link followPreferences}. */
export const changePreferences = (change: Change) =>
  call("change_preferences", z.null(), { change });
