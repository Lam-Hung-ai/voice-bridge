import * as z from "zod";
import { call, follow } from "../../shared/ipc/client";

// Khớp với src-tauri/src/preferences.rs; bài thử của Rust so đúng các trường này.
export const preferencesSchema = z.strictObject({
  language: z.enum(["system", "vi", "en"]),
  talkKey: z.string(),
  keepHistory: z.enum(["nothing", "oneDay", "fourteenDays", "forever"]),
  startAtLogin: z.boolean(),
});

export type Preferences = z.infer<typeof preferencesSchema>;

/** Tên và giá trị của đúng một mục. */
export type Change = {
  [Kind in keyof Preferences]: { kind: Kind; value: Preferences[Kind] };
}[keyof Preferences];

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
