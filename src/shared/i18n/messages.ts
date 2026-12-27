import type { ErrorCode } from "../ipc/error-codes";

/** Thêm câu mới thì phải thêm cho cả hai ngôn ngữ; thiếu là không qua được kiểm tra kiểu. */
export interface Messages {
  starting: string;
  ready: string;
  listening: string;
  processing: string;
  statusLabel: string;
  sourcesLabel: string;
  lastTurn: string;
  inserted: (characters: number, host: string) => string;
  maybeIncomplete: string;
  source: Record<"opening" | "ready" | "noDictation", string>;
  errors: Record<ErrorCode, string>;
}

const en: Messages = {
  starting: "Starting…",
  ready: "Ready. Hold the talk key and speak.",
  listening: "Listening",
  processing: "Turning speech into text",
  statusLabel: "Status",
  sourcesLabel: "Chat pages",
  lastTurn: "Last sentence",
  inserted: (characters: number, host: string) => `${String(characters)} characters from ${host}`,
  maybeIncomplete: "some words may be missing",
  source: {
    opening: "Opening",
    ready: "Ready",
    noDictation: "No dictation button. You may need to sign in.",
  },
  errors: {
    ENGINE_NOT_RUNNING: "The dictation engine is not running.",
    ENGINE_UNREACHABLE:
      "Another program is answering in place of the dictation engine. Close any older version that is still running.",
    PORT_IN_USE:
      "Another program is using the connection the browser extension needs (port 8766). Close it and this will start by itself.",
    EXTENSION_NOT_CONNECTED:
      "The browser extension is not connected. Open your browser and check that the extension is on.",
    EXTENSION_OUTDATED: "The browser extension is older than this app. Update the extension.",
    APP_OUTDATED: "This app is older than the browser extension. Update the app.",
    CONSENT_NEEDED:
      "The browser extension is waiting for your permission. Open its welcome page in the browser.",
    NO_CHAT_PAGE: "No chat page is open.",
    NO_MICROPHONE: "No microphone was found.",
    MICROPHONE_FAILED: "The microphone could not be opened.",
    MICROPHONE_LOST: "The microphone was disconnected while you were speaking.",
    CANCELLED: "Cancelled.",
    NO_SPEECH: "No speech was heard.",
    TAPPED_TOO_FAST: "The key was released too soon. Hold it while you speak.",
    NOT_RECORDING: "Nothing is being recorded.",
    ALREADY_RECORDING: "Already listening.",
    NOTHING_TO_RETRY: "There is no earlier recording to try again.",
    BUSY: "The chat page is busy.",
    PAGE_DISCONNECTED: "The chat page was closed or reloaded.",
    PAGE_NOT_RESPONDING: "The chat page is not responding.",
    PAGE_NOT_READY:
      "The chat page is not ready. You may need to sign in, or close a message on that page.",
    PAGE_BUTTON_UNKNOWN: "The chat page has changed and the dictation button could not be found.",
    PAGE_MICROPHONE_FAILED: "The chat page could not start dictation.",
    PAGE_RETURNED_NOTHING: "The chat page returned no text.",
    PAGE_TEXT_INCOMPLETE: "The chat page returned only part of the text.",
    PAGE_FAILED: "The chat page failed.",
    UNSUPPORTED: "This is not supported on your system yet.",
    DESKTOP_FAILED: "The system refused to open the window or to paste the text.",
    FILE_UNREADABLE: "The audio file could not be read.",
    BAD_COMMAND: "The command was not understood.",
    INTERNAL: "Something went wrong inside the app. Restart it to try again.",
  },
};

const vi: Messages = {
  starting: "Đang khởi động…",
  ready: "Sẵn sàng. Giữ phím nói rồi nói.",
  listening: "Đang nghe",
  processing: "Đang chuyển thành chữ",
  statusLabel: "Trạng thái",
  sourcesLabel: "Trang chat",
  lastTurn: "Câu gần nhất",
  inserted: (characters: number, host: string) => `${String(characters)} ký tự từ ${host}`,
  maybeIncomplete: "có thể thiếu chữ",
  source: {
    opening: "Đang mở",
    ready: "Sẵn sàng",
    noDictation: "Không thấy nút đọc chính tả. Có thể bạn cần đăng nhập.",
  },
  errors: {
    ENGINE_NOT_RUNNING: "Bộ phận nghe chưa chạy.",
    ENGINE_UNREACHABLE:
      "Một chương trình khác đang trả lời thay cho bộ phận nghe. Hãy tắt bản cũ nếu còn chạy.",
    PORT_IN_USE:
      "Một chương trình khác đang chiếm kết nối mà tiện ích trình duyệt cần (cổng 8766). Tắt chương trình đó thì ứng dụng tự chạy tiếp.",
    EXTENSION_NOT_CONNECTED:
      "Tiện ích trình duyệt chưa kết nối. Hãy mở trình duyệt và xem tiện ích đã bật chưa.",
    EXTENSION_OUTDATED: "Tiện ích trình duyệt cũ hơn ứng dụng này. Hãy cập nhật tiện ích.",
    APP_OUTDATED: "Ứng dụng này cũ hơn tiện ích trình duyệt. Hãy cập nhật ứng dụng.",
    CONSENT_NEEDED:
      "Tiện ích trình duyệt đang đợi bạn cho phép. Hãy mở trang chào mừng của tiện ích.",
    NO_CHAT_PAGE: "Chưa mở trang chat nào.",
    NO_MICROPHONE: "Không tìm thấy micro.",
    MICROPHONE_FAILED: "Không mở được micro.",
    MICROPHONE_LOST: "Micro bị ngắt khi bạn đang nói.",
    CANCELLED: "Đã hủy.",
    NO_SPEECH: "Không nghe thấy tiếng nói.",
    TAPPED_TOO_FAST: "Bạn nhả phím quá sớm. Hãy giữ phím trong lúc nói.",
    NOT_RECORDING: "Chưa bắt đầu nghe.",
    ALREADY_RECORDING: "Đang nghe rồi.",
    NOTHING_TO_RETRY: "Không có câu nào trước đó để thử lại.",
    BUSY: "Trang chat đang bận.",
    PAGE_DISCONNECTED: "Trang chat đã đóng hoặc tải lại.",
    PAGE_NOT_RESPONDING: "Trang chat không phản hồi.",
    PAGE_NOT_READY:
      "Trang chat chưa sẵn sàng. Có thể bạn cần đăng nhập, hoặc đóng một thông báo trên trang đó.",
    PAGE_BUTTON_UNKNOWN: "Trang chat đã đổi giao diện nên không tìm thấy nút đọc chính tả.",
    PAGE_MICROPHONE_FAILED: "Trang chat không bật được đọc chính tả.",
    PAGE_RETURNED_NOTHING: "Trang chat không trả về chữ nào.",
    PAGE_TEXT_INCOMPLETE: "Trang chat chỉ trả về một phần câu.",
    PAGE_FAILED: "Trang chat bị lỗi.",
    UNSUPPORTED: "Hệ điều hành của bạn chưa được hỗ trợ việc này.",
    DESKTOP_FAILED: "Hệ thống không cho mở cửa sổ hoặc dán chữ.",
    FILE_UNREADABLE: "Không đọc được tệp âm thanh.",
    BAD_COMMAND: "Lệnh không hợp lệ.",
    INTERNAL: "Ứng dụng gặp lỗi bên trong. Hãy mở lại ứng dụng để thử lại.",
  },
};

export const messages = { en, vi };

export type Language = keyof typeof messages;
