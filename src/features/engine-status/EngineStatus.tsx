import { useEffect, useState } from "react";
import { useMessages } from "../../shared/i18n";
import { followEngine, type EngineState, type EngineView } from "../../shared/ipc/engine-view";
import type { ErrorCode } from "../../shared/ipc/error-codes";

const EXTENSION_PROBLEM: Record<Exclude<EngineState["extension"], "connected">, ErrorCode> = {
  disconnected: "EXTENSION_NOT_CONNECTED",
  outdated: "EXTENSION_OUTDATED",
  appOutdated: "APP_OUTDATED",
  needsConsent: "CONSENT_NEEDED",
};

export function EngineStatus() {
  const text = useMessages();
  const [view, setView] = useState<EngineView>({ kind: "starting" });

  useEffect(
    () =>
      followEngine(setView, () => {
        setView({ kind: "stopped", code: "INTERNAL" });
      }),
    [],
  );

  return (
    <section aria-label={text.statusLabel}>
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

function Running({ state }: { state: EngineState }) {
  const text = useMessages();
  const { extension, sources } = state;
  if (extension !== "connected") {
    return <p role="alert">{text.errors[EXTENSION_PROBLEM[extension]]}</p>;
  }
  if (sources.length === 0) return <p role="alert">{text.errors.NO_CHAT_PAGE}</p>;
  return (
    <>
      <Activity state={state} />
      <ul aria-label={text.sourcesLabel}>
        {sources.map(({ host, status }) => (
          <li key={host}>
            <span>{host}</span>
            <span className={status}>{text.source[status]}</span>
          </li>
        ))}
      </ul>
      <LastTurn turn={state.lastTurn} />
    </>
  );
}

function Activity({ state }: { state: EngineState }) {
  const text = useMessages();
  if (state.recording) return <p role="status">{text.listening}</p>;
  if (state.processing) return <p role="status">{text.processing}</p>;
  const usable = state.sources.some((source) => source.status === "ready");
  return usable && <Ready talkKey={state.talkKey} />;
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
