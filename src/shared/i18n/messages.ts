import type { HistoryState, KeyStatus, Notice, SourceStatus } from "../ipc/engine-view";
import type { ErrorCode } from "../ipc/error-codes";

/** Thêm câu mới thì phải thêm cho cả hai ngôn ngữ; thiếu là không qua được kiểm tra kiểu. */
export interface Messages {
  /** Cho `Intl`: ngày giờ viết theo ngôn ngữ này. */
  locale: string;
  starting: string;
  ready: (shortcut: string) => string;
  /** Vì sao phím nói chưa dùng được. */
  talkKey: Record<Exclude<KeyStatus["kind"], "ready" | "taken">, (shortcut: string) => string> & {
    taken: (shortcut: string, by: string) => string;
  };
  overlay: {
    opening: (site: string) => string;
    endsIn: (seconds: number) => string;
    cancelled: string;
    interrupted: string;
    recover: string;
    later: string;
    undo: string;
    retry: string;
    cancel: string;
    finish: string;
    notice: Record<Notice, string>;
  };
  history: {
    title: string;
    keeping: Record<HistoryState["keep"], string>;
    failing: string;
    empty: string;
    copy: string;
    copied: string;
    copyFailed: string;
    retry: string;
    retrying: string;
    recover: string;
    more: string;
    interrupted: string;
    draft: (site: string) => string;
    seconds: (seconds: number) => string;
  };
  settings: {
    title: string;
    change: string;
    cancel: string;
    talkKey: string;
    pressKeys: string;
    speaking: string;
    general: string;
    microphone: string;
    defaultMicrophone: string;
    unplugged: (name: string) => string;
    unpluggedHint: (name: string) => string;
    tryIt: string;
    tryItHint: (key: string) => string;
    overlayPosition: string;
    positions: Record<"bottom" | "top", string>;
    language: string;
    languages: Record<"system" | "vi" | "en", string>;
    keepHistory: string;
    keep: Record<HistoryState["keep"], string>;
    eraseWarning: string;
    erase: string;
    startAtLogin: string;
    runsInBackground: string;
    quit: string;
  };
  listening: string;
  processing: string;
  openingPages: string;
  statusLabel: string;
  welcome: {
    title: string;
    /** Điều phải biết trước khi đồng ý. Đổi ý nghĩa thì tăng `TERMS` trong settings.rs để hỏi lại. */
    facts: readonly string[];
    where: string;
    which: string;
    agree: string;
    noBrowser: string;
  };
  sources: {
    title: string;
    order: string;
    place: (site: string) => string;
    status: Record<SourceStatus, string>;
    signIn: string;
    look: string;
    moveUp: (site: string) => string;
    remove: (site: string) => string;
    add: (site: string) => string;
  };
  lastTurn: string;
  inserted: (characters: number, host: string) => string;
  maybeIncomplete: string;
  errors: Record<ErrorCode, string>;
}

const en: Messages = {
  locale: "en",
  starting: "Starting…",
  ready: (shortcut) => `Ready. Hold ${shortcut} and speak.`,
  talkKey: {
    starting: (shortcut) => `Setting up ${shortcut}…`,
    taken: (shortcut, by) =>
      `${shortcut} is already used for “${by}”. Remove that shortcut and this will start by itself.`,
    needsPermission: (shortcut) =>
      `The system has not allowed this app to use ${shortcut}. Allow it in System Settings → Privacy & Security → Accessibility.`,
    blocked: (shortcut) =>
      `${shortcut} is paused because a password field is open. It works again when that field closes.`,
    lost: (shortcut) => `The connection that listens for ${shortcut} was lost. Restart the app.`,
    unsupported: (shortcut) =>
      `${shortcut} cannot be used on this desktop yet. Assign a system shortcut to “vbctl toggle” instead.`,
  },
  overlay: {
    opening: (site) => `Opening ${site}…`,
    endsIn: (seconds) => `${String(seconds)} s left`,
    cancelled: "Cancelled",
    interrupted: "Recover your unfinished sentence?",
    recover: "Recover",
    later: "Later",
    undo: "Undo",
    retry: "Try again",
    cancel: "Cancel",
    finish: "Finish",
    notice: {
      holdToTalk: "Hold the key while you speak",
      copied: "The text is in your clipboard",
      maybeIncomplete: "Some words may be missing",
      notSaved: "This sentence was not saved to history",
    },
  },
  history: {
    title: "History",
    keeping: {
      nothing:
        "History is off. Nothing is saved, so an unfinished sentence cannot be recovered if the app stops suddenly.",
      oneDay: "What you say is kept on this computer for 1 day, so you can find it again.",
      fourteenDays: "What you say is kept on this computer for 14 days, so you can find it again.",
      forever: "What you say is kept on this computer until you turn history off.",
    },
    failing:
      "History could not be saved. Dictation still works, but new sentences are not kept. The disk may be full.",
    empty: "Nothing here yet.",
    copy: "Copy",
    copied: "Copied",
    copyFailed: "Could not copy. Select the text and copy it instead.",
    retry: "Try again",
    retrying: "Trying again…",
    recover: "Recover",
    more: "Show older",
    interrupted: "Unfinished sentence",
    draft: (site) => `Text that was already in the ${site} message box`,
    seconds: (seconds) => `${String(seconds)} s of speech`,
  },
  settings: {
    title: "Settings",
    change: "Change",
    cancel: "Cancel",
    talkKey: "Talk key",
    pressKeys: "Press the new key…",
    speaking: "Key and microphone",
    general: "General",
    microphone: "Microphone",
    defaultMicrophone: "Same as the system",
    unplugged: (name) => `${name} (not plugged in)`,
    unpluggedHint: (name) =>
      `${name} is not plugged in. Until it is back, the system microphone is used.`,
    tryIt: "Try it",
    tryItHint: (key) => `Click here, hold ${key} and speak`,
    overlayPosition: "Where to show that you are being heard",
    positions: { bottom: "Bottom of the screen", top: "Top of the screen" },
    language: "Language",
    languages: { system: "Same as the system", vi: "Tiếng Việt", en: "English" },
    keepHistory: "Keep history",
    keep: {
      nothing: "Do not keep",
      oneDay: "1 day",
      fourteenDays: "14 days",
      forever: "Forever",
    },
    eraseWarning:
      "Everything in your history is deleted now. From then on nothing you say is saved, so an unfinished sentence cannot be recovered.",
    erase: "Delete and turn off",
    startAtLogin: "Start when I sign in",
    runsInBackground: "Closing this window keeps Voice bridge running",
    quit: "Quit",
  },
  listening: "Listening",
  processing: "Turning speech into text",
  openingPages: "Opening your chat pages. You can already speak.",
  statusLabel: "Status",
  welcome: {
    title: "Before you start",
    facts: [
      "While you hold the talk key, your voice is sent to the chat page you choose below. That page turns it into text, under its own privacy policy.",
      "Nothing goes to us. What you say is kept only on this computer, for 14 days. You can change that later.",
      "Chat providers did not design their pages for this. They could limit an account that is used this way.",
      "The app only presses the dictation button. It never sends a message.",
    ],
    where: "Where do you use Claude?",
    which: "Use these chat pages. If one fails, the next one takes over.",
    agree: "Agree and start",
    noBrowser:
      "No supported browser was found. Install Chrome, Chromium or Brave, then open this app again.",
  },
  sources: {
    title: "Chat pages",
    order: "The first page is used first. The others take over when it fails.",
    place: (site) => `Where you are signed in to ${site}`,
    status: {
      closed: "Closed. It opens by itself the next time you speak.",
      opening: "Opening",
      noExtension: "This browser does not have the Voice bridge extension yet.",
      ready: "Ready",
      needsSignIn: "Sign in to use this page.",
      noDictation:
        "No dictation button. Close any message on that page. If the page is not in English, Vietnamese or Chinese, try switching it to English.",
      failing: "It failed a moment ago, so another page is used first.",
    },
    signIn: "Sign in",
    look: "Show page",
    moveUp: (site) => `Move ${site} up`,
    remove: (site) => `Stop using ${site}`,
    add: (site) => `Add ${site}`,
  },
  lastTurn: "Last sentence",
  inserted: (characters: number, host: string) => `${String(characters)} characters from ${host}`,
  maybeIncomplete: "some words may be missing",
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
    SIGN_IN_NEEDED: "The chat page is asking you to sign in. Open Voice bridge to do that.",
    PAGE_NOT_READY: "The chat page is not ready. There may be a message to close on that page.",
    PAGE_BUTTON_UNKNOWN: "The chat page has changed and the dictation button could not be found.",
    PAGE_MICROPHONE_FAILED: "The chat page could not start dictation.",
    PAGE_RETURNED_NOTHING: "The chat page returned no text.",
    PAGE_TEXT_INCOMPLETE: "The chat page returned only part of the text.",
    PAGE_FAILED: "The chat page failed.",
    HISTORY_UNAVAILABLE: "The history could not be opened.",
    RECORDING_GONE: "The recording of this sentence has been deleted, so it cannot be tried again.",
    NOT_SET_UP: "Open Voice bridge and choose your chat pages first.",
    BAD_SHORTCUT:
      "That key cannot be the talk key. Use a function key such as F9, or add Ctrl, Alt or Super.",
    SETTINGS_NOT_SAVED: "The settings could not be saved. The disk may be full.",
    UNSUPPORTED: "This is not supported on your system yet.",
    DESKTOP_FAILED: "The system refused to open the window or to paste the text.",
    FILE_UNREADABLE: "The audio file could not be read.",
    BAD_COMMAND: "The command was not understood.",
    INTERNAL: "Something went wrong inside the app. Restart it to try again.",
  },
};

const vi: Messages = {
  locale: "vi",
  starting: "Đang khởi động…",
  ready: (shortcut) => `Sẵn sàng. Giữ ${shortcut} rồi nói.`,
  talkKey: {
    starting: (shortcut) => `Đang chuẩn bị phím ${shortcut}…`,
    taken: (shortcut, by) =>
      `Phím ${shortcut} đang được dùng cho “${by}”. Bỏ lệnh gán đó thì ứng dụng tự nhận phím.`,
    needsPermission: (shortcut) =>
      `Hệ thống chưa cho ứng dụng dùng phím ${shortcut}. Hãy cho phép trong Cài đặt hệ thống → Quyền riêng tư & Bảo mật → Trợ năng.`,
    blocked: (shortcut) =>
      `Phím ${shortcut} tạm ngừng vì đang mở ô nhập mật khẩu. Đóng ô đó thì dùng lại được.`,
    lost: (shortcut) => `Mất kết nối nghe phím ${shortcut}. Hãy mở lại ứng dụng.`,
    unsupported: (shortcut) =>
      `Chưa dùng được phím ${shortcut} trên màn hình làm việc này. Hãy gán một phím của hệ thống cho lệnh “vbctl toggle”.`,
  },
  overlay: {
    opening: (site) => `Đang mở ${site}…`,
    endsIn: (seconds) => `Còn ${String(seconds)} giây`,
    cancelled: "Đã hủy",
    interrupted: "Khôi phục câu đang nói dở?",
    recover: "Khôi phục",
    later: "Để sau",
    undo: "Hoàn tác",
    retry: "Thử lại",
    cancel: "Hủy",
    finish: "Xong",
    notice: {
      holdToTalk: "Giữ phím trong lúc nói",
      copied: "Chữ đã nằm trong clipboard",
      maybeIncomplete: "Có thể thiếu chữ",
      notSaved: "Câu này không được lưu vào lịch sử",
    },
  },
  history: {
    title: "Lịch sử",
    keeping: {
      nothing:
        "Lịch sử đang tắt. Không lưu gì cả, nên ứng dụng tắt đột ngột thì không khôi phục được câu đang nói dở.",
      oneDay: "Câu bạn nói được lưu trên máy này 1 ngày để tìm lại.",
      fourteenDays: "Câu bạn nói được lưu trên máy này 14 ngày để tìm lại.",
      forever: "Câu bạn nói được lưu trên máy này tới khi bạn tắt lịch sử.",
    },
    failing:
      "Không ghi được lịch sử. Bạn vẫn nói ra chữ bình thường, nhưng câu mới không được lưu. Có thể đĩa đã đầy.",
    empty: "Chưa có câu nào.",
    copy: "Sao chép",
    copied: "Đã chép",
    copyFailed: "Không chép được. Hãy bôi đen chữ rồi tự chép.",
    retry: "Thử lại",
    retrying: "Đang thử lại…",
    recover: "Khôi phục",
    more: "Xem câu cũ hơn",
    interrupted: "Câu nói dở",
    draft: (site) => `Chữ có sẵn trong ô nhập của ${site}`,
    seconds: (seconds) => `${String(seconds)} giây nói`,
  },
  settings: {
    title: "Cài đặt",
    change: "Đổi",
    cancel: "Thôi",
    talkKey: "Phím nói",
    pressKeys: "Hãy bấm phím mới…",
    speaking: "Phím và micro",
    general: "Chung",
    microphone: "Micro",
    defaultMicrophone: "Theo hệ thống",
    unplugged: (name) => `${name} (chưa cắm)`,
    unpluggedHint: (name) =>
      `${name} chưa được cắm. Trong lúc đó, ứng dụng dùng micro của hệ thống.`,
    tryIt: "Nói thử",
    tryItHint: (key) => `Bấm vào đây, giữ ${key} rồi nói`,
    overlayPosition: "Vị trí khung báo đang nghe",
    positions: { bottom: "Cạnh dưới màn hình", top: "Cạnh trên màn hình" },
    language: "Ngôn ngữ",
    languages: { system: "Theo hệ thống", vi: "Tiếng Việt", en: "English" },
    keepHistory: "Giữ lịch sử",
    keep: {
      nothing: "Không lưu",
      oneDay: "1 ngày",
      fourteenDays: "14 ngày",
      forever: "Mãi mãi",
    },
    eraseWarning:
      "Mọi câu trong lịch sử sẽ bị xóa ngay. Từ đó không có gì bạn nói được lưu, nên không khôi phục được câu đang nói dở.",
    erase: "Xóa và tắt lịch sử",
    startAtLogin: "Khởi động cùng máy",
    runsInBackground: "Đóng cửa sổ này thì Voice bridge vẫn chạy ngầm",
    quit: "Thoát hẳn",
  },
  listening: "Đang nghe",
  processing: "Đang chuyển thành chữ",
  openingPages: "Đang mở trang chat. Bạn nói được rồi.",
  statusLabel: "Trạng thái",
  welcome: {
    title: "Trước khi bắt đầu",
    facts: [
      "Trong lúc bạn giữ phím nói, giọng của bạn được gửi tới trang chat bạn chọn dưới đây. Trang đó chuyển thành chữ, theo chính sách riêng tư của họ.",
      "Không có gì gửi cho chúng tôi. Câu bạn nói chỉ lưu trên máy này 14 ngày, và đổi được sau.",
      "Nhà cung cấp không làm trang chat cho cách dùng này. Họ có thể hạn chế tài khoản dùng như vậy.",
      "Ứng dụng chỉ bấm nút đọc chính tả, không bao giờ gửi tin nhắn.",
    ],
    where: "Bạn đang dùng Claude ở đâu?",
    which: "Dùng các trang chat này. Trang này hỏng thì trang sau thay.",
    agree: "Đồng ý và bắt đầu",
    noBrowser:
      "Không tìm thấy trình duyệt nào dùng được. Hãy cài Chrome, Chromium hoặc Brave rồi mở lại ứng dụng.",
  },
  sources: {
    title: "Trang chat",
    order: "Trang đầu được dùng trước. Các trang sau thay khi nó hỏng.",
    place: (site) => `Nơi bạn đã đăng nhập ${site}`,
    status: {
      closed: "Đang đóng. Lần tới bạn nói, trang tự mở.",
      opening: "Đang mở",
      noExtension: "Trình duyệt này chưa cài tiện ích Voice bridge.",
      ready: "Sẵn sàng",
      needsSignIn: "Cần đăng nhập trang này.",
      noDictation:
        "Không thấy nút đọc chính tả. Hãy đóng thông báo trên trang đó nếu có. Trang không dùng tiếng Việt, Anh hay Trung thì thử đổi nó sang tiếng Anh.",
      failing: "Vừa bị lỗi nên tạm dùng trang khác trước.",
    },
    signIn: "Đăng nhập",
    look: "Xem trang",
    moveUp: (site) => `Đưa ${site} lên trên`,
    remove: (site) => `Thôi dùng ${site}`,
    add: (site) => `Thêm ${site}`,
  },
  lastTurn: "Câu gần nhất",
  inserted: (characters: number, host: string) => `${String(characters)} ký tự từ ${host}`,
  maybeIncomplete: "có thể thiếu chữ",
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
    SIGN_IN_NEEDED: "Trang chat đang đòi đăng nhập. Hãy mở Voice bridge để đăng nhập.",
    PAGE_NOT_READY: "Trang chat chưa sẵn sàng. Có thể có một thông báo cần đóng trên trang đó.",
    PAGE_BUTTON_UNKNOWN: "Trang chat đã đổi giao diện nên không tìm thấy nút đọc chính tả.",
    PAGE_MICROPHONE_FAILED: "Trang chat không bật được đọc chính tả.",
    PAGE_RETURNED_NOTHING: "Trang chat không trả về chữ nào.",
    PAGE_TEXT_INCOMPLETE: "Trang chat chỉ trả về một phần câu.",
    PAGE_FAILED: "Trang chat bị lỗi.",
    HISTORY_UNAVAILABLE: "Không mở được lịch sử.",
    RECORDING_GONE: "Bản thu của câu này đã bị xóa nên không thử lại được.",
    NOT_SET_UP: "Hãy mở Voice bridge và chọn trang chat trước.",
    BAD_SHORTCUT:
      "Không dùng phím đó làm phím nói được. Hãy chọn phím chức năng như F9, hoặc bấm kèm Ctrl, Alt hay Super.",
    SETTINGS_NOT_SAVED: "Không ghi được cài đặt. Có thể đĩa đã đầy.",
    UNSUPPORTED: "Hệ điều hành của bạn chưa được hỗ trợ việc này.",
    DESKTOP_FAILED: "Hệ thống không cho mở cửa sổ hoặc dán chữ.",
    FILE_UNREADABLE: "Không đọc được tệp âm thanh.",
    BAD_COMMAND: "Lệnh không hợp lệ.",
    INTERNAL: "Ứng dụng gặp lỗi bên trong. Hãy mở lại ứng dụng để thử lại.",
  },
};

export const messages = { en, vi };

export type Language = keyof typeof messages;
