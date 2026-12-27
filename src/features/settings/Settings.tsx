import { useEffect, useState } from "react";
import { useMessages } from "../../shared/i18n";
import { errorCodeOf } from "../../shared/ipc/client";
import type { ErrorCode } from "../../shared/ipc/error-codes";
import { useEngineView } from "../../shared/ipc/use-engine-view";
import { changePreferences, followPreferences, type Change, type Preferences } from "./preferences";
import { shortcutOf } from "./shortcut";
import "./settings.css";

export function Settings() {
  const text = useMessages();
  const [preferences, setPreferences] = useState<Preferences | null>(null);
  const [problem, setProblem] = useState<ErrorCode | null>(null);

  useEffect(
    () =>
      followPreferences(setPreferences, (error) => {
        setProblem(errorCodeOf(error));
      }),
    [],
  );

  // Giao diện không tự coi là đã đổi: ô nào cũng hiện đúng giá trị Rust báo lại, nên ghi hỏng thì ô tự về như cũ.
  const change = (wanted: Change) => {
    setProblem(null);
    changePreferences(wanted).catch((error: unknown) => {
      setProblem(errorCodeOf(error));
    });
  };

  return (
    <section aria-label={text.settings.title} className="settings">
      <h2>{text.settings.title}</h2>
      {problem && <p role="alert">{text.errors[problem]}</p>}
      {preferences && (
        <>
          <TalkKey preferences={preferences} change={change} />
          <Language preferences={preferences} change={change} />
          <KeepHistory preferences={preferences} change={change} />
          <StartAtLogin preferences={preferences} change={change} />
        </>
      )}
    </section>
  );
}

interface Row {
  preferences: Preferences;
  change: (change: Change) => void;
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

function StartAtLogin({ preferences, change }: Row) {
  const text = useMessages();
  return (
    <label className="row">
      <span>{text.settings.startAtLogin}</span>
      <input
        type="checkbox"
        checked={preferences.startAtLogin}
        onChange={(event) => {
          change({ kind: "startAtLogin", value: event.target.checked });
        }}
      />
    </label>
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
