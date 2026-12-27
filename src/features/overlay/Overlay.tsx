import { useEffect, useReducer, type ReactNode } from "react";
import { useMessages } from "../../shared/i18n";
import { followEngine, type EngineState, type EngineView } from "../../shared/ipc/engine-view";
import { siteName } from "../../shared/sites";
import { talk, type TalkAction } from "./talk";
import "./overlay.css";

const CROSS = "M4 4l8 8M12 4l-8 8";
const BARS = 9;
const FLAT: readonly number[] = Array.from({ length: BARS }, () => 0);

interface Shown {
  state: EngineState | null;
  /** Độ to của những lần báo gần nhất, mới nhất ở cuối. */
  levels: readonly number[];
}

function next({ levels }: Shown, view: EngineView): Shown {
  if (view.kind !== "running") return { state: null, levels: FLAT };
  const { state } = view;
  return {
    state,
    levels: state.recording ? [...levels.slice(1), state.recording.level] : FLAT,
  };
}

/**
 * Khung nổi chỉ vẽ đúng thứ engine bảo. Cửa sổ hiện hay ẩn, to nhỏ ra sao là việc của Rust
 * (src-tauri/src/overlay.rs), nên giao diện treo cũng không làm micro mở hay đóng sai.
 */
export function Overlay() {
  const [{ state, levels }, update] = useReducer(next, { state: null, levels: FLAT });

  useEffect(
    () =>
      followEngine(update, () => {
        update({ kind: "starting" }); // không hiểu engine nói gì thì thà không hiện còn hơn hiện sai
      }),
    [],
  );

  return state && <Content state={state} levels={levels} />;
}

function Content({ state, levels }: { state: EngineState; levels: readonly number[] }) {
  const text = useMessages();
  const { overlay, recording } = state;
  switch (overlay.kind) {
    case "hidden":
      return null;
    case "listening":
      return (
        <Pill>
          <Wave levels={levels} />
          {recording && <Clock recording={recording} />}
          {overlay.handsFree && (
            <>
              <IconButton action="cancel" label={text.overlay.cancel} icon={CROSS} />
              <IconButton action="finish" label={text.overlay.finish} icon="M3 8.5l3.5 3.5L13 5" />
            </>
          )}
        </Pill>
      );
    case "processing":
      return <Busy label={text.processing} />;
    case "openingPage":
      return <Busy label={text.overlay.opening(siteName(overlay.host))} />;
    case "cancelled":
      return (
        <Pill>
          <span role="status">{text.overlay.cancelled}</span>
          <TextButton action="again" label={text.overlay.undo} />
        </Pill>
      );
    case "interrupted":
      return (
        <Pill>
          <span role="alert">{text.overlay.interrupted}</span>
          <TextButton action="again" label={text.overlay.recover} />
          <IconButton action="cancel" label={text.overlay.later} icon={CROSS} />
        </Pill>
      );
    case "failed":
      return (
        <Pill>
          <span className="mark" aria-hidden="true">
            !
          </span>
          <span className="message" role="alert">
            {text.errors[overlay.code]}
          </span>
          {overlay.canRetry && <TextButton action="again" label={text.overlay.retry} />}
        </Pill>
      );
    case "notice":
      return (
        <Pill>
          <span role="status">{text.overlay.notice[overlay.notice]}</span>
        </Pill>
      );
  }
}

const Pill = ({ children }: { children: ReactNode }) => <div className="pill">{children}</div>;

function Busy({ label }: { label: string }) {
  return (
    <Pill>
      <span className="spinner" aria-hidden="true" />
      <span role="status">{label}</span>
    </Pill>
  );
}

/** Mỗi vạch là độ to của một lần đo thật. Im lặng thì phẳng, để người dùng biết micro có nghe thấy mình không. */
function Wave({ levels }: { levels: readonly number[] }) {
  const text = useMessages();
  return (
    <span className="wave" role="img" aria-label={text.listening}>
      {levels.map((level, bar) => (
        <span key={bar} style={{ height: `${String(Math.round(15 + 85 * level))}%` }} />
      ))}
    </span>
  );
}

function Clock({ recording }: { recording: NonNullable<EngineState["recording"]> }) {
  const text = useMessages();
  if (recording.endsInMs !== null) {
    const seconds = Math.ceil(recording.endsInMs / 1000);
    return <span className="ending">{text.overlay.endsIn(seconds)}</span>;
  }
  const seconds = Math.floor(recording.elapsedMs / 1000);
  const rest = String(seconds % 60).padStart(2, "0");
  return <span className="clock">{`${String(Math.floor(seconds / 60))}:${rest}`}</span>;
}

/** Không gửi được thì engine đã tắt, và khung nổi cũng sắp ẩn theo. */
const send = (action: TalkAction) => () => {
  talk(action).catch(() => undefined);
};

function IconButton({ action, label, icon }: { action: TalkAction; label: string; icon: string }) {
  return (
    <button
      type="button"
      className={action}
      aria-label={label}
      title={label}
      onClick={send(action)}
    >
      <svg viewBox="0 0 16 16" aria-hidden="true">
        <path d={icon} />
      </svg>
    </button>
  );
}

function TextButton({ action, label }: { action: TalkAction; label: string }) {
  return (
    <button type="button" className="text" onClick={send(action)}>
      {label}
    </button>
  );
}
