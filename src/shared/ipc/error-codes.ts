import * as z from "zod";

// Khớp với crates/core/src/error_code.rs; tests/contract/error-codes.json giữ hai bên không lệch nhau.
export const ERROR_CODES = [
  "ENGINE_NOT_RUNNING",
  "ENGINE_UNREACHABLE",
  "PORT_IN_USE",
  "EXTENSION_NOT_CONNECTED",
  "EXTENSION_OUTDATED",
  "APP_OUTDATED",
  "CONSENT_NEEDED",
  "NO_CHAT_PAGE",
  "NO_MICROPHONE",
  "MICROPHONE_FAILED",
  "MICROPHONE_LOST",
  "CANCELLED",
  "NO_SPEECH",
  "TAPPED_TOO_FAST",
  "NOT_RECORDING",
  "ALREADY_RECORDING",
  "NOTHING_TO_RETRY",
  "BUSY",
  "PAGE_DISCONNECTED",
  "PAGE_NOT_RESPONDING",
  "SIGN_IN_NEEDED",
  "PAGE_NOT_READY",
  "PAGE_BUTTON_UNKNOWN",
  "PAGE_MICROPHONE_FAILED",
  "PAGE_MICROPHONE_BLOCKED",
  "PAGE_RETURNED_NOTHING",
  "PAGE_TEXT_INCOMPLETE",
  "PAGE_FAILED",
  "HISTORY_UNAVAILABLE",
  "RECORDING_GONE",
  "NOT_SET_UP",
  "BAD_SHORTCUT",
  "SETTINGS_NOT_SAVED",
  "UNSUPPORTED",
  "DESKTOP_FAILED",
  "FILE_UNREADABLE",
  "BAD_COMMAND",
  "INTERNAL",
] as const;

export type ErrorCode = (typeof ERROR_CODES)[number];

/** Engine mới hơn giao diện thì có thể gửi mã chưa biết. */
export const errorCodeSchema = z.enum(ERROR_CODES).catch("INTERNAL");
