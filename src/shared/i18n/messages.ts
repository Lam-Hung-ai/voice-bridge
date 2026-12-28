import type { HistoryState, KeyStatus, Notice, SourceStatus } from "../ipc/engine-view";
import type { ErrorCode } from "../ipc/error-codes";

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
    emptyHint: string;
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
    checkForUpdates: string;
    startAtLogin: string;
    runsInBackground: string;
    quit: string;
  };
  listening: string;
  processing: string;
  openingPages: string;
  noUsablePage: string;
  extensionMissing: string;
  statusLabel: string;
  tabs: Record<"home" | "history" | "settings", string>;
  tabsLabel: string;
  extensionGuide: {
    title: string;
    intro: string;
    openAddress: (where: string) => string;
    developerMode: string;
    developerModeCorner: string;
    eachPlace: string;
    developerModeName: string;
    loadUnpackedName: string;
    loadFolder: string;
    loadFolderHint: string;
    downloadZip: string;
    openDownload: string;
    done: string;
    copy: (what: string) => string;
    copied: string;
  };
  welcome: {
    title: string;
    /** Điều phải biết trước khi đồng ý. Đổi ý nghĩa thì tăng `TERMS` trong settings.rs để hỏi lại. */
    facts: readonly string[];
    where: string;
    which: string;
    agree: string;
    noBrowser: string;
    steps: readonly [string, string];
    stepsLabel: string;
    summary: (sites: string, place: string) => string;
    chooseOne: string;
  };
  sources: {
    title: string;
    order: string;
    place: (site: string) => string;
    status: Record<SourceStatus, string>;
    signIn: string;
    allowMicrophone: string;
    look: string;
    moveUp: (site: string) => string;
    remove: (site: string) => string;
    add: (site: string) => string;
    removed: (site: string) => string;
    undo: string;
  };
  support: {
    newVersion: (version: string) => string;
    getIt: string;
    report: string;
    prepare: string;
    readFirst: string;
    contents: string;
    copyAndOpen: string;
    pasteThere: string;
    close: string;
  };
  lastTurn: string;
  inserted: (characters: number, host: string) => string;
  maybeIncomplete: string;
  errors: Record<ErrorCode, string>;
}

/** Chọn một trong hai ngôn ngữ. Hai câu nằm cạnh nhau; thiếu một câu là không qua được kiểm tra kiểu. */
type Say = <T>(en: T, vi: T) => T;

const write = (say: Say): Messages => ({
  locale: say("en", "vi"),
  starting: say("Starting…", "Đang khởi động…"),
  ready: say(
    (shortcut) => `Ready. Hold ${shortcut} and speak.`,
    (shortcut) => `Sẵn sàng. Giữ ${shortcut} rồi nói.`,
  ),
  talkKey: {
    starting: say(
      (shortcut) => `Setting up ${shortcut}…`,
      (shortcut) => `Đang chuẩn bị phím ${shortcut}…`,
    ),
    taken: say(
      (shortcut, by) =>
        `${shortcut} is already used for “${by}”. Remove that shortcut and this will start by itself.`,
      (shortcut, by) =>
        `Phím ${shortcut} đang được dùng cho “${by}”. Bỏ lệnh gán đó thì ứng dụng tự nhận phím.`,
    ),
    needsPermission: say(
      (shortcut) =>
        `The system has not allowed this app to use ${shortcut}. Allow it in System Settings → Privacy & Security → Accessibility.`,
      (shortcut) =>
        `Hệ thống chưa cho ứng dụng dùng phím ${shortcut}. Hãy cho phép trong Cài đặt hệ thống → Quyền riêng tư & Bảo mật → Trợ năng.`,
    ),
    needsExtension: say(
      (shortcut) =>
        `The Voice bridge helper for GNOME is not running yet. Log out and log in again, then ${shortcut} starts working by itself.`,
      (shortcut) =>
        `Tiện ích GNOME của Voice bridge chưa chạy. Đăng xuất rồi đăng nhập lại, phím ${shortcut} sẽ tự dùng được.`,
    ),
    blocked: say(
      (shortcut) =>
        `${shortcut} is paused because a password field is open. It works again when that field closes.`,
      (shortcut) =>
        `Phím ${shortcut} tạm ngừng vì đang mở ô nhập mật khẩu. Đóng ô đó thì dùng lại được.`,
    ),
    lost: say(
      (shortcut) => `The connection that listens for ${shortcut} was lost. Restart the app.`,
      (shortcut) => `Mất kết nối nghe phím ${shortcut}. Hãy mở lại ứng dụng.`,
    ),
    unsupported: say(
      (shortcut) =>
        `${shortcut} cannot be used on this desktop yet. Assign a system shortcut to “vbctl toggle” instead.`,
      (shortcut) =>
        `Chưa dùng được phím ${shortcut} trên màn hình làm việc này. Hãy gán một phím của hệ thống cho lệnh “vbctl toggle”.`,
    ),
  },
  overlay: {
    opening: say(
      (site) => `Opening ${site}…`,
      (site) => `Đang mở ${site}…`,
    ),
    endsIn: say(
      (seconds) => `${String(seconds)} s left`,
      (seconds) => `Còn ${String(seconds)} giây`,
    ),
    cancelled: say("Cancelled", "Đã hủy"),
    interrupted: say("Recover your unfinished sentence?", "Khôi phục câu đang nói dở?"),
    recover: say("Recover", "Khôi phục"),
    later: say("Later", "Để sau"),
    undo: say("Undo", "Hoàn tác"),
    retry: say("Try again", "Thử lại"),
    cancel: say("Cancel", "Hủy"),
    finish: say("Finish", "Xong"),
    notice: {
      holdToTalk: say("Hold the key while you speak", "Giữ phím trong lúc nói"),
      copied: say("The text is in your clipboard", "Chữ đã nằm trong clipboard"),
      maybeIncomplete: say("Some words may be missing", "Có thể thiếu chữ"),
      notSaved: say("This sentence was not saved to history", "Câu này không được lưu vào lịch sử"),
    },
  },
  history: {
    title: say("History", "Lịch sử"),
    keeping: {
      nothing: say(
        "History is off. Nothing is saved, so an unfinished sentence cannot be recovered if the app stops suddenly.",
        "Lịch sử đang tắt. Không lưu gì cả, nên ứng dụng tắt đột ngột thì không khôi phục được câu đang nói dở.",
      ),
      oneDay: say(
        "What you say is kept on this computer for 1 day, so you can find it again.",
        "Câu bạn nói được lưu trên máy này 1 ngày để tìm lại.",
      ),
      fourteenDays: say(
        "What you say is kept on this computer for 14 days, so you can find it again.",
        "Câu bạn nói được lưu trên máy này 14 ngày để tìm lại.",
      ),
      forever: say(
        "What you say is kept on this computer until you turn history off.",
        "Câu bạn nói được lưu trên máy này tới khi bạn tắt lịch sử.",
      ),
    },
    failing: say(
      "History could not be saved. Dictation still works, but new sentences are not kept. The disk may be full.",
      "Không ghi được lịch sử. Bạn vẫn nói ra chữ bình thường, nhưng câu mới không được lưu. Có thể đĩa đã đầy.",
    ),
    empty: say("Nothing here yet.", "Chưa có câu nào."),
    emptyHint: say(
      "Hold the talk key and speak. What you say shows up here.",
      "Giữ phím nói rồi nói. Câu bạn nói sẽ hiện ở đây.",
    ),
    copy: say("Copy", "Sao chép"),
    copied: say("Copied", "Đã chép"),
    copyFailed: say(
      "Could not copy. Select the text and copy it instead.",
      "Không chép được. Hãy bôi đen chữ rồi tự chép.",
    ),
    retry: say("Try again", "Thử lại"),
    retrying: say("Trying again…", "Đang thử lại…"),
    recover: say("Recover", "Khôi phục"),
    more: say("Show older", "Xem câu cũ hơn"),
    interrupted: say("Unfinished sentence", "Câu nói dở"),
    draft: say(
      (site) => `Text that was already in the ${site} message box`,
      (site) => `Chữ có sẵn trong ô nhập của ${site}`,
    ),
    seconds: say(
      (seconds) => `${String(seconds)} s of speech`,
      (seconds) => `${String(seconds)} giây nói`,
    ),
  },
  settings: {
    title: say("Settings", "Cài đặt"),
    change: say("Change", "Đổi"),
    cancel: say("Cancel", "Thôi"),
    talkKey: say("Talk key", "Phím nói"),
    pressKeys: say("Press the new key…", "Hãy bấm phím mới…"),
    speaking: say("Key and microphone", "Phím và micro"),
    general: say("General", "Chung"),
    microphone: say("Microphone", "Micro"),
    defaultMicrophone: say("Same as the system", "Theo hệ thống"),
    unplugged: say(
      (name) => `${name} (not plugged in)`,
      (name) => `${name} (chưa cắm)`,
    ),
    unpluggedHint: say(
      (name) => `${name} is not plugged in. Until it is back, the system microphone is used.`,
      (name) => `${name} chưa được cắm. Trong lúc đó, ứng dụng dùng micro của hệ thống.`,
    ),
    tryIt: say("Try it", "Nói thử"),
    tryItHint: say(
      (key) => `Click here, hold ${key} and speak`,
      (key) => `Bấm vào đây, giữ ${key} rồi nói`,
    ),
    overlayPosition: say("Where to show that you are being heard", "Vị trí khung báo đang nghe"),
    positions: {
      bottom: say("Bottom of the screen", "Cạnh dưới màn hình"),
      top: say("Top of the screen", "Cạnh trên màn hình"),
    },
    language: say("Language", "Ngôn ngữ"),
    languages: {
      system: say("Same as the system", "Theo hệ thống"),
      vi: "Tiếng Việt",
      en: "English",
    },
    keepHistory: say("Keep history", "Giữ lịch sử"),
    keep: {
      nothing: say("Do not keep", "Không lưu"),
      oneDay: say("1 day", "1 ngày"),
      fourteenDays: say("14 days", "14 ngày"),
      forever: say("Forever", "Mãi mãi"),
    },
    eraseWarning: say(
      "Everything in your history is deleted now. From then on nothing you say is saved, so an unfinished sentence cannot be recovered.",
      "Mọi câu trong lịch sử sẽ bị xóa ngay. Từ đó không có gì bạn nói được lưu, nên không khôi phục được câu đang nói dở.",
    ),
    erase: say("Delete and turn off", "Xóa và tắt lịch sử"),
    checkForUpdates: say(
      "Tell me about new versions (asks GitHub once a day)",
      "Báo khi có bản mới (mỗi ngày hỏi GitHub một lần)",
    ),
    startAtLogin: say("Start when I sign in", "Khởi động cùng máy"),
    runsInBackground: say(
      "Closing this window keeps Voice bridge running",
      "Đóng cửa sổ này thì Voice bridge vẫn chạy ngầm",
    ),
    quit: say("Quit", "Thoát hẳn"),
  },
  listening: say("Listening", "Đang nghe"),
  processing: say("Turning speech into text", "Đang chuyển thành chữ"),
  openingPages: say(
    "Opening your chat pages. You can already speak.",
    "Đang mở trang chat. Bạn nói được rồi.",
  ),
  noUsablePage: say(
    "No chat page can be used yet. See what each one needs below.",
    "Chưa trang chat nào dùng được. Xem từng trang cần gì ở bên dưới.",
  ),
  extensionMissing: say(
    "One step left: add the browser extension, as shown below.",
    "Còn một bước: cài tiện ích trình duyệt theo hướng dẫn bên dưới.",
  ),
  statusLabel: say("Status", "Trạng thái"),
  tabs: {
    home: say("Home", "Trang chính"),
    history: say("History", "Lịch sử"),
    settings: say("Settings", "Cài đặt"),
  },
  tabsLabel: say("Sections", "Các phần"),
  extensionGuide: {
    title: say("Add the browser extension", "Cài tiện ích trình duyệt"),
    intro: say(
      "You only do this once. The app cannot do it for you.",
      "Chỉ làm một lần. Ứng dụng không tự làm thay bạn được.",
    ),
    openAddress: say(
      (where) => `Open ${where} and paste this into the address bar:`,
      (where) => `Mở ${where} rồi dán dòng này vào thanh địa chỉ:`,
    ),
    developerMode: say(
      "Turn on “Developer mode” and leave it on.",
      "Bật “Chế độ dành cho nhà phát triển” (Developer mode) và để nguyên.",
    ),
    developerModeCorner: say(
      "The switch is in the top right corner.",
      "Công tắc nằm ở góc trên bên phải.",
    ),
    eachPlace: say("Do all three steps in each of them.", "Làm cả ba bước ở từng nơi."),
    developerModeName: say("Developer mode", "Chế độ dành cho nhà phát triển"),
    loadUnpackedName: say("Load unpacked", "Tải tiện ích đã giải nén"),
    loadFolder: say(
      "Press “Load unpacked” and choose this folder:",
      "Bấm “Tải tiện ích đã giải nén” (Load unpacked) rồi chọn thư mục này:",
    ),
    loadFolderHint: say(
      "In the folder window you can press Ctrl+L and paste the path.",
      "Trong hộp chọn thư mục, bấm Ctrl+L rồi dán đường dẫn.",
    ),
    downloadZip: say(
      "Download voice-bridge-extension-….zip, unzip it into a folder you will keep, then press “Load unpacked” and choose that folder.",
      "Tải tệp voice-bridge-extension-….zip, giải nén vào một thư mục bạn sẽ giữ lại, bấm “Tải tiện ích đã giải nén” (Load unpacked) rồi chọn thư mục đó.",
    ),
    openDownload: say("Open the download page", "Mở trang tải"),
    done: say(
      "That is all. The app reopens the chat page and this guide disappears.",
      "Vậy là xong. Ứng dụng tự mở lại trang chat và hướng dẫn này tự biến mất.",
    ),
    copy: say(
      (what) => `Copy ${what}`,
      (what) => `Sao chép ${what}`,
    ),
    copied: say("Copied", "Đã chép"),
  },
  welcome: {
    title: say("Before you start", "Trước khi bắt đầu"),
    facts: [
      say(
        "While you hold the talk key, your voice is sent to the chat page you choose below. That page turns it into text, under its own privacy policy.",
        "Trong lúc bạn giữ phím nói, giọng của bạn được gửi tới trang chat bạn chọn dưới đây. Trang đó chuyển thành chữ, theo chính sách riêng tư của họ.",
      ),
      say(
        "Nothing goes to us. What you say is kept only on this computer, for 14 days. You can change that later.",
        "Không có gì gửi cho chúng tôi. Câu bạn nói chỉ lưu trên máy này 14 ngày, và đổi được sau.",
      ),
      say(
        "Chat providers did not design their pages for this. They could limit an account that is used this way.",
        "Nhà cung cấp không làm trang chat cho cách dùng này. Họ có thể hạn chế tài khoản dùng như vậy.",
      ),
      say(
        "The app only presses the dictation button. It never sends a message.",
        "Ứng dụng chỉ bấm nút đọc chính tả, không bao giờ gửi tin nhắn.",
      ),
    ],
    where: say("Where do you use Claude?", "Bạn đang dùng Claude ở đâu?"),
    which: say(
      "Use these chat pages. If one fails, the next one takes over.",
      "Dùng các trang chat này. Trang này hỏng thì trang sau thay.",
    ),
    agree: say("Agree and start", "Đồng ý và bắt đầu"),
    steps: [
      say("Agree and choose chat pages", "Đồng ý và chọn trang chat"),
      say("Add the browser extension", "Cài tiện ích trình duyệt"),
    ],
    stepsLabel: say("Setup steps", "Các bước cài đặt"),
    summary: say(
      (sites, place) => `Will use ${sites} in ${place}.`,
      (sites, place) => `Sẽ dùng ${sites} trong ${place}.`,
    ),
    chooseOne: say("Choose at least one chat page.", "Hãy chọn ít nhất một trang chat."),
    noBrowser: say(
      "No supported browser was found. Install Chrome, Chromium or Brave, then open this app again.",
      "Không tìm thấy trình duyệt nào dùng được. Hãy cài Chrome, Chromium hoặc Brave rồi mở lại ứng dụng.",
    ),
  },
  sources: {
    title: say("Chat pages", "Trang chat"),
    order: say(
      "The first page is used first. The others take over when it fails.",
      "Trang đầu được dùng trước. Các trang sau thay khi nó hỏng.",
    ),
    place: say(
      (site) => `Where you are signed in to ${site}`,
      (site) => `Nơi bạn đã đăng nhập ${site}`,
    ),
    status: {
      closed: say(
        "Closed. It opens by itself the next time you speak.",
        "Đang đóng. Lần tới bạn nói, trang tự mở.",
      ),
      opening: say("Opening", "Đang mở"),
      noExtension: say(
        "This browser does not have the Voice bridge extension yet.",
        "Trình duyệt này chưa cài tiện ích Voice bridge.",
      ),
      ready: say("Ready", "Sẵn sàng"),
      needsSignIn: say("Sign in to use this page.", "Cần đăng nhập trang này."),
      microphoneBlocked: say(
        "Your browser blocks the microphone for this page. Allowing it also covers your own tabs of this site, until you stop using it here.",
        "Trình duyệt đang chặn micro của trang này. Cho phép thì áp dụng cả cho tab bạn tự mở, tới khi bạn thôi dùng trang này ở đây.",
      ),
      noDictation: say(
        "No dictation button. Close any message on that page. If the page is not in English, Vietnamese or Chinese, try switching it to English.",
        "Không thấy nút đọc chính tả. Hãy đóng thông báo trên trang đó nếu có. Trang không dùng tiếng Việt, Anh hay Trung thì thử đổi nó sang tiếng Anh.",
      ),
      failing: say(
        "It failed a moment ago, so another page is used first.",
        "Vừa bị lỗi nên tạm dùng trang khác trước.",
      ),
    },
    signIn: say("Sign in", "Đăng nhập"),
    allowMicrophone: say("Allow microphone", "Cho phép micro"),
    look: say("Show page", "Xem trang"),
    moveUp: say(
      (site) => `Move ${site} up`,
      (site) => `Đưa ${site} lên trên`,
    ),
    remove: say(
      (site) => `Stop using ${site}`,
      (site) => `Thôi dùng ${site}`,
    ),
    add: say(
      (site) => `Add ${site}`,
      (site) => `Thêm ${site}`,
    ),
    removed: say(
      (site) => `Stopped using ${site}.`,
      (site) => `Đã thôi dùng ${site}.`,
    ),
    undo: say("Undo", "Hoàn tác"),
  },
  support: {
    newVersion: say(
      (version) => `Version ${version} is out.`,
      (version) => `Đã có bản ${version}.`,
    ),
    getIt: say("See how to update", "Xem cách cập nhật"),
    report: say("Report a problem", "Báo lỗi"),
    prepare: say("Write a report…", "Soạn báo cáo…"),
    readFirst: say(
      "Read this before you send it: anyone can see the reports on GitHub. It does not contain what you said, and your name, email and folders are hidden.",
      "Đọc lại trước khi gửi: báo cáo trên GitHub ai cũng xem được. Ở đây không có câu bạn nói; tên, email và đường dẫn thư mục của bạn đã được che.",
    ),
    contents: say("What will be copied", "Nội dung sẽ được chép"),
    copyAndOpen: say("Copy and open GitHub", "Sao chép và mở GitHub"),
    pasteThere: say(
      "Copied. Paste it on the page that opened, and describe what happened.",
      "Đã chép. Dán vào trang vừa mở, rồi kể chuyện gì đã xảy ra.",
    ),
    close: say("Close", "Đóng"),
  },
  lastTurn: say("Last sentence", "Câu gần nhất"),
  inserted: say(
    (characters, host) => `${String(characters)} characters from ${host}`,
    (characters, host) => `${String(characters)} ký tự từ ${host}`,
  ),
  maybeIncomplete: say("some words may be missing", "có thể thiếu chữ"),
  errors: {
    ENGINE_NOT_RUNNING: say("The dictation engine is not running.", "Bộ phận nghe chưa chạy."),
    ENGINE_UNREACHABLE: say(
      "Another program is answering in place of the dictation engine. Close any older version that is still running.",
      "Một chương trình khác đang trả lời thay cho bộ phận nghe. Hãy tắt bản cũ nếu còn chạy.",
    ),
    PORT_IN_USE: say(
      "Another program is using the connection the browser extension needs (port 8766). Close it and this will start by itself.",
      "Một chương trình khác đang chiếm kết nối mà tiện ích trình duyệt cần (cổng 8766). Tắt chương trình đó thì ứng dụng tự chạy tiếp.",
    ),
    EXTENSION_NOT_CONNECTED: say(
      "The browser extension is not connected. Open your browser and check that the extension is on.",
      "Tiện ích trình duyệt chưa kết nối. Hãy mở trình duyệt và xem tiện ích đã bật chưa.",
    ),
    EXTENSION_OUTDATED: say(
      "The browser extension is older than this app. Open chrome://extensions and press reload on Voice bridge.",
      "Tiện ích trình duyệt cũ hơn ứng dụng này. Mở chrome://extensions rồi bấm nút tải lại ở Voice bridge.",
    ),
    APP_OUTDATED: say(
      "This app is older than the browser extension. Update the app.",
      "Ứng dụng này cũ hơn tiện ích trình duyệt. Hãy cập nhật ứng dụng.",
    ),
    CONSENT_NEEDED: say(
      "The browser extension is waiting for your permission. Click its icon menu in the browser and choose Options.",
      "Tiện ích trình duyệt đang đợi bạn cho phép. Mở menu của biểu tượng tiện ích trong trình duyệt rồi chọn Tùy chọn.",
    ),
    NO_CHAT_PAGE: say("No chat page is open.", "Chưa mở trang chat nào."),
    NO_MICROPHONE: say("No microphone was found.", "Không tìm thấy micro."),
    MICROPHONE_FAILED: say(
      "The microphone could not be opened. Check that this computer's privacy settings let Voice bridge use it.",
      "Không mở được micro. Hãy xem cài đặt quyền riêng tư của máy có cho Voice bridge dùng micro không.",
    ),
    MICROPHONE_LOST: say(
      "The microphone was disconnected while you were speaking.",
      "Micro bị ngắt khi bạn đang nói.",
    ),
    CANCELLED: say("Cancelled.", "Đã hủy."),
    NO_SPEECH: say("No speech was heard.", "Không nghe thấy tiếng nói."),
    TAPPED_TOO_FAST: say(
      "The key was released too soon. Hold it while you speak.",
      "Bạn nhả phím quá sớm. Hãy giữ phím trong lúc nói.",
    ),
    NOT_RECORDING: say("Nothing is being recorded.", "Chưa bắt đầu nghe."),
    ALREADY_RECORDING: say("Already listening.", "Đang nghe rồi."),
    NOTHING_TO_RETRY: say(
      "There is no earlier recording to try again.",
      "Không có câu nào trước đó để thử lại.",
    ),
    BUSY: say("The chat page is busy.", "Trang chat đang bận."),
    PAGE_DISCONNECTED: say(
      "The chat page was closed or reloaded.",
      "Trang chat đã đóng hoặc tải lại.",
    ),
    PAGE_NOT_RESPONDING: say("The chat page is not responding.", "Trang chat không phản hồi."),
    SIGN_IN_NEEDED: say(
      "You are not signed in to the chat page. Open Voice bridge to sign in.",
      "Bạn chưa đăng nhập trang chat. Hãy mở Voice bridge để đăng nhập.",
    ),
    PAGE_NOT_READY: say(
      "The chat page is not ready. There may be a message to close on that page.",
      "Trang chat chưa sẵn sàng. Có thể có một thông báo cần đóng trên trang đó.",
    ),
    PAGE_BUTTON_UNKNOWN: say(
      "The chat page has changed and the dictation button could not be found.",
      "Trang chat đã đổi giao diện nên không tìm thấy nút đọc chính tả.",
    ),
    PAGE_MICROPHONE_FAILED: say(
      "The chat page could not start dictation.",
      "Trang chat không bật được đọc chính tả.",
    ),
    PAGE_MICROPHONE_BLOCKED: say(
      "The browser blocks the microphone for the chat page. Allow it in chrome://settings/content/microphone.",
      "Trình duyệt đang chặn micro của trang chat. Cho phép lại ở chrome://settings/content/microphone.",
    ),
    PAGE_RETURNED_NOTHING: say(
      "The chat page returned no text.",
      "Trang chat không trả về chữ nào.",
    ),
    PAGE_TEXT_INCOMPLETE: say(
      "The chat page returned only part of the text.",
      "Trang chat chỉ trả về một phần câu.",
    ),
    PAGE_FAILED: say("The chat page failed.", "Trang chat bị lỗi."),
    HISTORY_UNAVAILABLE: say("The history could not be opened.", "Không mở được lịch sử."),
    RECORDING_GONE: say(
      "The recording of this sentence has been deleted, so it cannot be tried again.",
      "Bản thu của câu này đã bị xóa nên không thử lại được.",
    ),
    NOT_SET_UP: say(
      "Open Voice bridge and choose your chat pages first.",
      "Hãy mở Voice bridge và chọn trang chat trước.",
    ),
    BAD_SHORTCUT: say(
      "That key cannot be the talk key. Use a function key such as F9, or add Ctrl, Alt or Super.",
      "Không dùng phím đó làm phím nói được. Hãy chọn phím chức năng như F9, hoặc bấm kèm Ctrl, Alt hay Super.",
    ),
    SETTINGS_NOT_SAVED: say(
      "The settings could not be saved. The disk may be full.",
      "Không ghi được cài đặt. Có thể đĩa đã đầy.",
    ),
    UNSUPPORTED: say(
      "This is not supported on your system yet.",
      "Hệ điều hành của bạn chưa được hỗ trợ việc này.",
    ),
    DESKTOP_FAILED: say(
      "The system refused to open the window or to paste the text.",
      "Hệ thống không cho mở cửa sổ hoặc dán chữ.",
    ),
    FILE_UNREADABLE: say("The audio file could not be read.", "Không đọc được tệp âm thanh."),
    BAD_COMMAND: say("The command was not understood.", "Lệnh không hợp lệ."),
    INTERNAL: say(
      "Something went wrong inside the app. Restart it to try again.",
      "Ứng dụng gặp lỗi bên trong. Hãy mở lại ứng dụng để thử lại.",
    ),
  },
});

export const messages = { en: write((en) => en), vi: write((_, vi) => vi) };

export type Language = keyof typeof messages;
