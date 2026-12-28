import {
  AudioLinesIcon,
  LoaderCircleIcon,
  MicIcon,
  TriangleAlertIcon,
  type LucideIcon,
} from "lucide-react";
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

function Badge({ icon: Icon, spin }: { icon: LucideIcon; spin?: boolean | undefined }) {
  return (
    <span className="badge">
      <Icon className={spin ? "spin" : undefined} />
    </span>
  );
}

/** Một câu cần người dùng làm gì đó. */
function Problem({ children }: { children: string }) {
  return (
    <p role="alert">
      <Badge icon={TriangleAlertIcon} />
      {children}
    </p>
  );
}

/** Một câu báo đang ra sao. */
function State({
  icon,
  spin,
  children,
}: {
  icon: LucideIcon;
  spin?: boolean | undefined;
  children: string;
}) {
  return (
    <p role="status">
      <Badge icon={icon} {...{ spin }} />
      {children}
    </p>
  );
}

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
      return (
        <State icon={LoaderCircleIcon} spin>
          {text.starting}
        </State>
      );
    case "stopped":
      return <Problem>{text.errors[view.code]}</Problem>;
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
    return <Problem>{missing ? text.extensionMissing : text.errors[problem]}</Problem>;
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
  if (state.recording) return <State icon={AudioLinesIcon}>{text.listening}</State>;
  if (state.processing) {
    return (
      <State icon={LoaderCircleIcon} spin>
        {text.processing}
      </State>
    );
  }
  const statuses = state.sources.map(({ status }) => status);
  if (!statuses.some((status) => WILL_WORK.includes(status))) {
    return <Problem>{text.noUsablePage}</Problem>;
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
      return <State icon={MicIcon}>{text.ready(shortcut)}</State>;
    case "starting":
      return (
        <State icon={LoaderCircleIcon} spin>
          {text.talkKey.starting(shortcut)}
        </State>
      );
    case "taken":
      return <Problem>{text.talkKey.taken(shortcut, status.by)}</Problem>;
    case "needsPermission":
    case "needsExtension":
    case "blocked":
    case "lost":
    case "unsupported":
      return <Problem>{text.talkKey[status.kind](shortcut)}</Problem>;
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
