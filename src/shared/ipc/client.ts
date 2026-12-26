import { invoke } from "@tauri-apps/api/core";
import * as z from "zod";

// CSP của ứng dụng cấm eval; không có dòng này zod vẫn thử tạo mã lúc chạy và bị báo vi phạm.
z.config({ jitless: true });

const publicErrorSchema = z.object({
  code: z.enum(["SERVER_NOT_RUNNING", "SERVER_TIMEOUT", "BAD_REPLY"]),
  message: z.string(),
});

/** `CONTRACT`: Rust và giao diện không khớp nhau. Người dùng không tự sửa được, đây là lỗi của ứng dụng. */
export type IpcErrorCode = z.infer<typeof publicErrorSchema>["code"] | "CONTRACT";

export class IpcError extends Error {
  override readonly name = "IpcError";
  readonly code: IpcErrorCode;

  constructor(code: IpcErrorCode, message: string, options?: ErrorOptions) {
    super(message, options);
    this.code = code;
  }
}

const contractError = (cause: unknown) =>
  new IpcError("CONTRACT", "Ứng dụng gặp lỗi bên trong", { cause });

/** Gọi một lệnh Rust và kiểm tra dữ liệu trả về. Mọi thất bại đều thành {@link IpcError}. */
export async function call<T>(command: string, reply: z.ZodType<T>): Promise<T> {
  let raw: unknown;
  try {
    raw = await invoke(command);
  } catch (e) {
    const known = publicErrorSchema.safeParse(e);
    throw known.success ? new IpcError(known.data.code, known.data.message) : contractError(e);
  }
  const parsed = reply.safeParse(raw);
  if (!parsed.success) throw contractError(parsed.error);
  return parsed.data;
}
