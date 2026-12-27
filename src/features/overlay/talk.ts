import * as z from "zod";
import { call } from "../../shared/ipc/client";

export type TalkAction = "cancel" | "finish" | "again";

/** Rust trả lời ngay khi nhận; việc xảy ra sau đó tới qua trạng thái engine. */
export const talk = (action: TalkAction) => call("talk", z.null(), { action });
