import * as z from "zod";
import { follow } from "./client";
import { errorCodeSchema } from "./error-codes";

// Khớp với crates/engine/src/state.rs; tests/contract giữ hai bên không lệch nhau.
const keyStatusSchema = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("starting") }),
  z.strictObject({ kind: z.literal("ready") }),
  z.strictObject({ kind: z.literal("taken"), by: z.string() }),
  z.strictObject({ kind: z.literal("needsPermission") }),
  z.strictObject({ kind: z.literal("needsExtension") }),
  z.strictObject({ kind: z.literal("blocked") }),
  z.strictObject({ kind: z.literal("lost") }),
  z.strictObject({ kind: z.literal("unsupported") }),
]);

const overlaySchema = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("hidden") }),
  z.strictObject({ kind: z.literal("listening"), handsFree: z.boolean() }),
  z.strictObject({ kind: z.literal("processing") }),
  z.strictObject({ kind: z.literal("openingPage"), host: z.string() }),
  z.strictObject({ kind: z.literal("cancelled") }),
  z.strictObject({ kind: z.literal("interrupted") }),
  z.strictObject({ kind: z.literal("failed"), code: errorCodeSchema, canRetry: z.boolean() }),
  z.strictObject({
    kind: z.literal("notice"),
    notice: z.enum(["holdToTalk", "copied", "maybeIncomplete", "notSaved"]),
  }),
]);

const historyStateSchema = z.strictObject({
  keep: z.enum(["nothing", "oneDay", "fourteenDays", "forever"]),
  failing: z.boolean(),
  revision: z.number(),
});

export const engineStateSchema = z.strictObject({
  extension: z.enum(["disconnected", "outdated", "appOutdated", "needsConsent", "connected"]),
  sources: z.array(
    z.strictObject({
      host: z.string(),
      status: z.enum([
        "closed",
        "opening",
        "noExtension",
        "ready",
        "needsSignIn",
        "microphoneBlocked",
        "noDictation",
        "failing",
      ]),
    }),
  ),
  recording: z
    .strictObject({
      turn: z.number(),
      elapsedMs: z.number(),
      level: z.number(),
      endsInMs: z.number().nullable(),
    })
    .nullable(),
  processing: z.strictObject({ turn: z.number() }).nullable(),
  lastTurn: z
    .strictObject({
      turn: z.number(),
      outcome: z.discriminatedUnion("kind", [
        z.strictObject({
          kind: z.literal("succeeded"),
          host: z.string(),
          characters: z.number(),
          maybeIncomplete: z.boolean(),
        }),
        z.strictObject({ kind: z.literal("failed"), code: errorCodeSchema }),
      ]),
    })
    .nullable(),
  talkKey: z.strictObject({ shortcut: z.string(), status: keyStatusSchema }).nullable(),
  history: historyStateSchema.nullable(),
  overlay: overlaySchema,
});

export const engineViewSchema = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("starting") }),
  z.strictObject({ kind: z.literal("running"), state: engineStateSchema }),
  z.strictObject({ kind: z.literal("stopped"), code: errorCodeSchema }),
]);

export type EngineState = z.infer<typeof engineStateSchema>;
export type SourceStatus = EngineState["sources"][number]["status"];
export type EngineView = z.infer<typeof engineViewSchema>;
export type KeyStatus = z.infer<typeof keyStatusSchema>;
export type HistoryState = z.infer<typeof historyStateSchema>;
export type OverlayState = z.infer<typeof overlaySchema>;
export type Notice = Extract<OverlayState, { kind: "notice" }>["notice"];

export const followEngine = (
  onView: (view: EngineView) => void,
  onError: (error: unknown) => void,
) =>
  follow(
    { command: "engine_view", event: "engine-view", schema: engineViewSchema },
    onView,
    onError,
  );
