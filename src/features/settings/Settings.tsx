import { useEffect, useId, useState } from "react";
import { useMessages } from "../../shared/i18n";
import type { ErrorCode } from "../../shared/ipc/error-codes";
import { quit, type Change, type Preferences } from "../../shared/ipc/preferences";
import { useEngineView } from "../../shared/ipc/use-engine-view";
import { MicrophoneSelect } from "./MicrophoneSelect";
import { shortcutOf } from "./shortcut";
import "./settings.css";

interface Row {
  preferences: Preferences;
  change: (change: Change) => void;
}

export function Settings({ preferences, problem, change }: Row & { problem: ErrorCode | null }) {
  const text = useMessages();
  return (
    <section aria-label={text.settings.title} className="settings">
      <h2>{text.settings.title}</h2>
      {problem && <p role="alert">{text.errors[problem]}</p>}
      <h3>{text.settings.speaking}</h3>
      <TalkKey preferences={preferences} change={change} />
      <MicrophoneSelect
        value={preferences.microphone}
        onChange={(value) => {
          change({ kind: "microphone", value });
        }}
      />
      <TryIt talkKey={preferences.talkKey} />
      <h3>{text.settings.general}</h3>
      <Language preferences={preferences} change={change} />
      <Position preferences={preferences} change={change} />
      <KeepHistory preferences={preferences} change={change} />
      <Switch kind="startAtLogin" {...{ preferences, change }} />
      <Switch kind="checkForUpdates" {...{ preferences, change }} />
      <Quit />
    </section>
  );
}

function TalkKey({ preferences, change }: Row) {
  const text = useMessages();
  const [waiting, setWaiting] = useState(false);

  useEffect(() => {
    if (!waiting) return;
    const onKey = (event: KeyboardEvent) => {
      event.preventDefault();
      event.stopPropagation();
      if (event.code === "Escape") {
        setWaiting(false);
        return;
      }
      const value = shortcutOf(event);
      if (!value) return;
      setWaiting(false);
      change({ kind: "talkKey", value });
    };
    const stop = () => {
      setWaiting(false);
    };
    addEventListener("keydown", onKey, true);
    addEventListener("blur", stop);
    return () => {
      removeEventListener("keydown", onKey, true);
      removeEventListener("blur", stop);
    };
  }, [waiting, change]);

  return (
    <div className="row">
      <span id="talk-key">{text.settings.talkKey}</span>
      <span className="value">
        <kbd>{waiting ? text.settings.pressKeys : preferences.talkKey}</kbd>
        <button
          type="button"
          aria-describedby="talk-key"
          onClick={() => {
            setWaiting(!waiting);
          }}
        >
          {waiting ? text.settings.cancel : text.settings.change}
        </button>
      </span>
      <KeyStatus />
    </div>
  );
}

/** Phím vừa chọn có dùng được không là do engine trả lời, sau khi đã thử giành nó. */
function KeyStatus() {
  const text = useMessages();
  const view = useEngineView();
  const key = view.kind === "running" ? view.state.talkKey : null;
  if (!key || key.status.kind === "ready" || key.status.kind === "starting") return null;
  const why =
    key.status.kind === "taken"
      ? text.talkKey.taken(key.shortcut, key.status.by)
      : text.talkKey[key.status.kind](key.shortcut);
  return <p role="alert">{why}</p>;
}

/** Chỗ nói thử ngay trong cửa sổ này. Chữ gõ vào đây không đi đâu cả. */
function TryIt({ talkKey }: { talkKey: string }) {
  const text = useMessages();
  const id = useId();
  return (
    <div className="row">
      <label htmlFor={id}>{text.settings.tryIt}</label>
      <textarea id={id} rows={2} placeholder={text.settings.tryItHint(talkKey)} />
    </div>
  );
}

const POSITIONS = ["bottom", "top"] as const;

function Position({ preferences, change }: Row) {
  const text = useMessages();
  return (
    <Choice
      label={text.settings.overlayPosition}
      value={preferences.overlayPosition}
      options={POSITIONS}
      names={text.settings.positions}
      onChange={(value) => {
        change({ kind: "overlayPosition", value });
      }}
    />
  );
}

const LANGUAGES = ["system", "vi", "en"] as const;

function Language({ preferences, change }: Row) {
  const text = useMessages();
  return (
    <Choice
      label={text.settings.language}
      value={preferences.language}
      options={LANGUAGES}
      names={text.settings.languages}
      onChange={(value) => {
        change({ kind: "language", value });
      }}
    />
  );
}

const KEEP = ["nothing", "oneDay", "fourteenDays", "forever"] as const;

function KeepHistory({ preferences, change }: Row) {
  const text = useMessages();
  const [confirming, setConfirming] = useState(false);
  return (
    <>
      <Choice
        label={text.settings.keepHistory}
        value={confirming ? "nothing" : preferences.keepHistory}
        options={KEEP}
        names={text.settings.keep}
        onChange={(value) => {
          const erases = value === "nothing" && preferences.keepHistory !== "nothing";
          setConfirming(erases);
          if (!erases) change({ kind: "keepHistory", value });
        }}
      />
      {confirming && (
        <div className="confirm" role="alert">
          <p>{text.settings.eraseWarning}</p>
          <button
            type="button"
            className="danger"
            onClick={() => {
              setConfirming(false);
              change({ kind: "keepHistory", value: "nothing" });
            }}
          >
            {text.settings.erase}
          </button>
          <button
            type="button"
            onClick={() => {
              setConfirming(false);
            }}
          >
            {text.settings.cancel}
          </button>
        </div>
      )}
    </>
  );
}

function Switch({ kind, preferences, change }: Row & { kind: "startAtLogin" | "checkForUpdates" }) {
  const text = useMessages();
  return (
    <label className="row">
      <span>{text.settings[kind]}</span>
      <input
        type="checkbox"
        checked={preferences[kind]}
        onChange={(event) => {
          change({ kind, value: event.target.checked });
        }}
      />
    </label>
  );
}

/** Khay cũng có mục này, nhưng có màn hình làm việc không có khay. */
function Quit() {
  const text = useMessages();
  const [failed, setFailed] = useState(false);
  return (
    <div className="row">
      <span id="quit">{text.settings.runsInBackground}</span>
      <button
        type="button"
        aria-describedby="quit"
        onClick={() => {
          quit().catch(() => {
            setFailed(true);
          });
        }}
      >
        {text.settings.quit}
      </button>
      {failed && <p role="alert">{text.errors.INTERNAL}</p>}
    </div>
  );
}

interface ChoiceProps<Value extends string> {
  label: string;
  value: Value;
  options: readonly Value[];
  names: Record<Value, string>;
  onChange: (value: Value) => void;
}

function Choice<Value extends string>(props: ChoiceProps<Value>) {
  const { label, value, options, names, onChange } = props;
  return (
    <label className="row">
      <span>{label}</span>
      <select
        value={value}
        onChange={(event) => {
          const chosen = options.find((option) => option === event.target.value);
          if (chosen) onChange(chosen);
        }}
      >
        {options.map((option) => (
          <option key={option} value={option}>
            {names[option]}
          </option>
        ))}
      </select>
    </label>
  );
}
