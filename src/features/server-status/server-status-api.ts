import * as z from "zod";
import { call } from "../../shared/ipc/client";

// Khớp với ServerStatus trong src-tauri/src/server.rs; tests/contract giữ hai bên không lệch nhau.
const serverStatusSchema = z.strictObject({
  extensionConnected: z.boolean(),
  recording: z.boolean(),
  processing: z.boolean(),
  sources: z.array(
    z.strictObject({
      host: z.string(),
      state: z.enum(["ready", "noDictation"]),
    }),
  ),
});

export type ServerStatus = z.infer<typeof serverStatusSchema>;
export type Source = ServerStatus["sources"][number];

export const getServerStatus = () => call("server_status", serverStatusSchema);
