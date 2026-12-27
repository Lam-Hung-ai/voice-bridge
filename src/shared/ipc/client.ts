import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import * as z from "zod";
import { errorCodeSchema, type ErrorCode } from "./error-codes";

// CSP của ứng dụng cấm eval; không có dòng này zod vẫn thử tạo mã lúc chạy và bị báo vi phạm.
z.config({ jitless: true });

/** Rust và giao diện không khớp nhau. Người dùng không tự sửa được, đây là lỗi của ứng dụng. */
export class IpcError extends Error {
  override readonly name = "IpcError";
}

const refusalSchema = z.object({ code: errorCodeSchema });

/** Mã lỗi Rust trả về cho một lệnh. Lỗi khác thì coi là lỗi của ứng dụng. */
export function errorCodeOf(error: unknown): ErrorCode {
  const refusal = refusalSchema.safeParse(error instanceof IpcError ? error.cause : undefined);
  return refusal.success ? refusal.data.code : "INTERNAL";
}

function check<T>(raw: unknown, schema: z.ZodType<T>, from: string): T {
  const parsed = schema.safeParse(raw);
  if (!parsed.success) throw new IpcError(from, { cause: parsed.error });
  return parsed.data;
}

/** Gọi một lệnh Rust và kiểm tra dữ liệu trả về. Mọi thất bại đều thành {@link IpcError}. */
export async function call<T>(
  command: string,
  reply: z.ZodType<T>,
  args?: Record<string, unknown>,
): Promise<T> {
  let raw: unknown;
  try {
    raw = await invoke(command, args);
  } catch (cause) {
    throw new IpcError(command, { cause });
  }
  return check(raw, reply, command);
}

/**
 * Theo dõi một giá trị ở phía Rust: `command` cho giá trị lúc này, `event` cho mỗi lần đổi.
 * Trả về hàm để thôi theo dõi.
 */
export function follow<T>(
  { command, event, schema }: { command: string; event: string; schema: z.ZodType<T> },
  onValue: (value: T) => void,
  onError: (error: unknown) => void,
): () => void {
  let live = true;
  let changed = false;
  const report = (error: unknown) => {
    if (live) onError(error);
  };

  const listening = listen(event, ({ payload }) => {
    changed = true;
    if (!live) return;
    try {
      onValue(check(payload, schema, event));
    } catch (error) {
      report(error);
    }
  });
  // Nghe trước rồi mới hỏi, để không lọt lần đổi nào ở giữa. Đã có lần đổi thì câu trả lời này là cũ.
  listening
    .then(() => call(command, schema))
    .then((value) => {
      if (live && !changed) onValue(value);
    })
    .catch(report);

  return () => {
    live = false;
    listening.then(
      (stop) => {
        stop();
      },
      () => undefined, // không nghe được thì đã báo ở trên
    );
  };
}
