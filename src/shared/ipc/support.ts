import * as z from "zod";
import { call, follow } from "./client";

/** Bản mới hơn bản đang chạy, ví dụ `0.3.0`. `null`: chưa thấy bản nào. */
export const followNewVersion = (
  onVersion: (version: string | null) => void,
  onError: (error: unknown) => void,
) =>
  follow(
    { command: "new_version", event: "new-version", schema: z.string().nullable() },
    onVersion,
    onError,
  );

/** Mở một trang của dự án trong trình duyệt. Địa chỉ nằm ở Rust. */
export const openPage = (page: "newVersion" | "reportProblem") =>
  call("open_page", z.null(), { page });

/** Tình trạng ứng dụng, để người dùng đọc rồi tự đính kèm khi báo lỗi. */
export const problemReport = () => call("problem_report", z.string());
