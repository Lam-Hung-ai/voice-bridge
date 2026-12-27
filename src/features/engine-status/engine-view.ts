import * as z from "zod";
import { follow } from "../../shared/ipc/client";
import { errorCodeSchema } from "../../shared/ipc/error-codes";

// Khớp với crates/engine/src/state.rs; tests/contract giữ hai bên không lệch nhau.
export const engineStateSchema = z.strictObject({
  extension: z.enum(["disconnected", "outdated", "appOutdated", "needsConsent", "connected"]),
  sources: z.array(
    z.strictObject({
      host: z.string(),
      status: z.enum(["opening", "ready", "noDictation"]),
    }),
  ),
  recording: z
    .strictObject({ turn: z.number(), elapsedMs: z.number(), level: z.number() })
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
});

export const engineViewSchema = z.discriminatedUnion("kind", [
  z.strictObject({ kind: z.literal("starting") }),
  z.strictObject({ kind: z.literal("running"), state: engineStateSchema }),
  z.strictObject({ kind: z.literal("stopped"), code: errorCodeSchema }),
]);

export type EngineState = z.infer<typeof engineStateSchema>;
export type EngineView = z.infer<typeof engineViewSchema>;

export const followEngine = (
  onView: (view: EngineView) => void,
  onError: (error: unknown) => void,
) =>
  follow(
    { command: "engine_view", event: "engine-view", schema: engineViewSchema },
    onView,
    onError,
  );
