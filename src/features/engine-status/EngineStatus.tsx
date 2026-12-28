import { useMessages } from "../../shared/i18n";
import type { EngineState, EngineView, SourceStatus } from "../../shared/ipc/engine-view";
import type { ErrorCode } from "../../shared/ipc/error-codes";
import { useEngineView } from "../../shared/ipc/use-engine-view";

const EXTENSION_PROBLEM: Record<Exclude<EngineState["extension"], "connected">, ErrorCode> = {
  disconnected: "EXTENSION_NOT_CONNECTED",
  outdated: "EXTENSION_OUTDATED",
  appOutdated: "APP_OUTDATED",
  needsConsent: "CONSENT_NEEDED",
};

export function EngineStatus() {
  const text = useMessages();
  const view = useEngineView();

  return (
    <section aria-label={text.statusLabel} className="card engine-status">
      <Body view={view} />
    </section>
  );
}

function Body({ view }: { view: EngineView }) {
  const text = useMessages();
  switch (view.kind) {
    case "starting":
      return <p role="status">{text.starting}</p>;
    case "stopped":
      return <p role="alert">{text.errors[view.code]}</p>;
    case "running":
      return <Running state={view.state} />;
  }
}

/** Trang đang đóng hoặc đang mở thì vẫn nói được: engine nghe trước, rồi đợi trang sau. */
const WILL_WORK: readonly SourceStatus[] = ["ready", "failing", "opening", "closed"];

function problemOf({ extension, sources }: EngineState): ErrorCode | null {
  // Trình duyệt đang tắt thì extension cũng không nối: đó không phải lỗi, nhấn phím là trang tự mở.
  if (extension === "disconnected" && sources.some(({ status }) => WILL_WORK.includes(status))) {
    return null;
  }
  if (extension !== "connected") return EXTENSION_PROBLEM[extension];
  return sources.length === 0 ? "NO_CHAT_PAGE" : null;
}

function Running({ state }: { state: EngineState }) {
  const text = useMessages();
  const problem = problemOf(state);
  if (problem) {
    // Đã mở trang mà không có tiện ích nào nối về: hướng dẫn cài nằm ngay dưới, đừng bảo "xem đã bật chưa".
    const missing =
      problem === "EXTENSION_NOT_CONNECTED" &&
      state.sources.some(({ status }) => status === "noExtension");
    return <p role="alert">{missing ? text.extensionMissing : text.errors[problem]}</p>;
  }
  return (
    <>
      <Activity state={state} />
      <LastTurn turn={state.lastTurn} />
    </>
  );
}

function Activity({ state }: { state: EngineState }) {
  const text = useMessages();
  if (state.recording) return <p role="status">{text.listening}</p>;
  if (state.processing) return <p role="status">{text.processing}</p>;
  const statuses = state.sources.map(({ status }) => status);
  if (!statuses.some((status) => WILL_WORK.includes(status))) {
    return <p role="alert">{text.noUsablePage}</p>;
  }
  const opening = statuses.includes("opening") && !statuses.includes("ready");
  return (
    <>
      <Ready talkKey={state.talkKey} />
      {opening && (
        <p role="status" className="hint">
          {text.openingPages}
        </p>
      )}
    </>
  );
}

/** `null`: engine đang chạy không tự nghe phím nào, nên không có gì để hướng dẫn. */
function Ready({ talkKey }: { talkKey: EngineState["talkKey"] }) {
  const text = useMessages();
  if (!talkKey) return null;
  const { shortcut, status } = talkKey;
  switch (status.kind) {
    case "ready":
      return <p role="status">{text.ready(shortcut)}</p>;
    case "starting":
      return <p role="status">{text.talkKey.starting(shortcut)}</p>;
    case "taken":
      return <p role="alert">{text.talkKey.taken(shortcut, status.by)}</p>;
    case "needsPermission":
    case "needsExtension":
    case "blocked":
    case "lost":
    case "unsupported":
      return <p role="alert">{text.talkKey[status.kind](shortcut)}</p>;
  }
}

function LastTurn({ turn }: { turn: EngineState["lastTurn"] }) {
  const text = useMessages();
  if (!turn) return null;
  const { outcome } = turn;
  const parts =
    outcome.kind === "failed"
      ? [text.errors[outcome.code]]
      : [text.inserted(outcome.characters, outcome.host)];
  if (outcome.kind === "succeeded" && outcome.maybeIncomplete) parts.push(text.maybeIncomplete);
  return (
    <p className="last-turn">
      {text.lastTurn}: {parts.join(", ")}
    </p>
  );
}
