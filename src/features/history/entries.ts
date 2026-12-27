import * as z from "zod";
import { call } from "../../shared/ipc/client";
import { errorCodeSchema } from "../../shared/ipc/error-codes";

// Khớp với crates/engine/src/history/mod.rs; tests/contract/history-page.json giữ hai bên không lệch nhau.
const common = { id: z.number(), at: z.number(), audioSeconds: z.number().nullable() };

const entrySchema = z.discriminatedUnion("kind", [
  z.strictObject({
    ...common,
    kind: z.literal("spoken"),
    text: z.string(),
    host: z.string(),
    maybeIncomplete: z.boolean(),
  }),
  z.strictObject({ ...common, kind: z.literal("failed"), code: errorCodeSchema }),
  z.strictObject({ ...common, kind: z.literal("interrupted") }),
  z.strictObject({ ...common, kind: z.literal("draft"), text: z.string(), host: z.string() }),
]);

export const historyPageSchema = z.strictObject({
  entries: z.array(entrySchema),
  more: z.boolean(),
});

export type Entry = z.infer<typeof entrySchema>;
export type HistoryPage = z.infer<typeof historyPageSchema>;

/** `before`: chỉ lấy những câu cũ hơn câu này. */
export const readPage = (before?: number) => call("history_page", historyPageSchema, { before });

/** Xong là khi câu đó đã có chữ, hoặc hỏng hẳn. */
export const retryEntry = (entry: number) => call("retry_entry", z.null(), { entry });

/**
 * Ghép một trang vừa đọc vào danh sách đang có. Trong khoảng trang đó phủ thì tin trang mới: câu nào không còn ở đó là đã bị xóa.
 * Ngoài khoảng đó thì giữ nguyên, để người dùng đang xem câu cũ không bị kéo về đầu.
 */
export function merge(old: HistoryPage, page: HistoryPage, before = Infinity): HistoryPage {
  const last = page.more ? (page.entries.at(-1)?.id ?? -Infinity) : -Infinity;
  const newer = old.entries.filter((entry) => entry.id >= before);
  const older = old.entries.filter((entry) => entry.id < last);
  return {
    entries: [...newer, ...page.entries, ...older],
    more: older.length > 0 ? old.more : page.more,
  };
}
