import {
  CheckIcon,
  CircleAlertIcon,
  CopyIcon,
  MessageSquareTextIcon,
  TriangleAlertIcon,
} from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { useMessages } from "../../shared/i18n";
import { errorCodeOf } from "../../shared/ipc/client";
import type { HistoryState } from "../../shared/ipc/engine-view";
import type { ErrorCode } from "../../shared/ipc/error-codes";
import { useEngineView } from "../../shared/ipc/use-engine-view";
import { siteName } from "../../shared/sites";
import { SiteLogo } from "../../shared/ui/logos";
import { merge, readPage, retryEntry, type Entry, type HistoryPage } from "./entries";
import "./history.css";

export function History() {
  const text = useMessages();
  const view = useEngineView();
  const history = view.kind === "running" ? view.state.history : null;
  if (!history) return null; // engine này không giữ lịch sử, hoặc chưa chạy
  return (
    <section aria-label={text.history.title} className="history">
      <h2>{text.history.title}</h2>
      <p className="keeping">{text.history.keeping[history.keep]}</p>
      {history.failing && <p role="alert">{text.history.failing}</p>}
      {history.keep !== "nothing" && <Entries revision={history.revision} />}
    </section>
  );
}

function Entries({ revision }: { revision: HistoryState["revision"] }) {
  const text = useMessages();
  const { page, error, load } = usePages(revision);
  if (error) return <p role="alert">{text.errors[error]}</p>;
  if (!page) return null;
  if (page.entries.length === 0) {
    return (
      <div className="card empty">
        <MessageSquareTextIcon className="big" />
        <p>{text.history.empty}</p>
        <p className="keeping">{text.history.emptyHint}</p>
      </div>
    );
  }
  return (
    <>
      <ul>
        {page.entries.map((entry) => (
          <Row
            key={entry.id}
            entry={entry}
            onRetried={() => {
              load(entry.id + 1); // câu cũ có thể nằm ngoài trang đầu
            }}
          />
        ))}
      </ul>
      {page.more && (
        <button
          type="button"
          onClick={() => {
            load(page.entries.at(-1)?.id);
          }}
        >
          {text.history.more}
        </button>
      )}
    </>
  );
}

function usePages(revision: number) {
  const [page, setPage] = useState<HistoryPage | null>(null);
  const [error, setError] = useState<ErrorCode | null>(null);

  const load = useCallback((before?: number) => {
    readPage(before).then(
      (read) => {
        setPage((old) => (old ? merge(old, read, before) : read));
        setError(null);
      },
      (reason: unknown) => {
        setError(errorCodeOf(reason));
      },
    );
  }, []);

  // Mỗi lần kho đổi là đọc lại trang đầu, nơi câu mới xuất hiện.
  useEffect(() => {
    load();
  }, [load, revision]);

  return { page, error, load };
}

function Row({ entry, onRetried }: { entry: Entry; onRetried: () => void }) {
  const text = useMessages();
  const [retrying, setRetrying] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);

  const retry = () => {
    setRetrying(true);
    setProblem(null);
    retryEntry(entry.id)
      .catch((reason: unknown) => {
        setProblem(text.errors[errorCodeOf(reason)]);
      })
      .finally(() => {
        setRetrying(false);
        onRetried();
      });
  };

  const words = "text" in entry ? entry.text : null;
  return (
    <li className="card">
      <p className="when">
        <Origin entry={entry} />
        <When at={entry.at} />
        <About entry={entry} />
      </p>
      {words !== null && <p className="words">{words}</p>}
      <div className="actions">
        {words !== null && (
          <Copy
            words={words}
            onProblem={() => {
              setProblem(text.history.copyFailed);
            }}
          />
        )}
        {entry.audioSeconds !== null && (
          <button type="button" disabled={retrying} onClick={retry}>
            {retrying
              ? text.history.retrying
              : entry.kind === "interrupted"
                ? text.history.recover
                : text.history.retry}
          </button>
        )}
      </div>
      {problem && <p role="alert">{problem}</p>}
    </li>
  );
}

/** Câu này ra từ trang nào; câu hỏng hay nói dở thì chưa có trang, chỉ có loại sự cố. */
function Origin({ entry }: { entry: Entry }) {
  switch (entry.kind) {
    case "spoken":
    case "draft":
      return <SiteLogo host={entry.host} small />;
    case "failed":
      return <TriangleAlertIcon className="bad" />;
    case "interrupted":
      return <CircleAlertIcon className="bad" />;
  }
}

/** Hôm nay thì chỉ ghi giờ. */
function When({ at }: { at: number }) {
  const { locale } = useMessages();
  const date = new Date(at);
  const today = date.toDateString() === new Date().toDateString();
  const format = new Intl.DateTimeFormat(locale, {
    timeStyle: "short",
    ...(today ? {} : { dateStyle: "short" }),
  });
  return <time dateTime={date.toISOString()}>{format.format(date)}</time>;
}

function About({ entry }: { entry: Entry }) {
  const text = useMessages();
  switch (entry.kind) {
    case "spoken":
      return entry.maybeIncomplete && <span className="bad">{text.maybeIncomplete}</span>;
    case "failed":
      return <span className="bad">{text.errors[entry.code]}</span>;
    case "interrupted":
      return (
        <span className="bad">
          {text.history.interrupted}
          {entry.audioSeconds !== null &&
            `, ${text.history.seconds(Math.round(entry.audioSeconds))}`}
        </span>
      );
    case "draft":
      return <span>{text.history.draft(siteName(entry.host))}</span>;
  }
}

function Copy({ words, onProblem }: { words: string; onProblem: () => void }) {
  const text = useMessages();
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (!copied) return;
    const timer = setTimeout(() => {
      setCopied(false);
    }, 2000);
    return () => {
      clearTimeout(timer);
    };
  }, [copied]);

  const copy = () => {
    navigator.clipboard.writeText(words).then(() => {
      setCopied(true);
    }, onProblem);
  };
  return (
    <button type="button" onClick={copy}>
      {copied ? <CheckIcon /> : <CopyIcon />}
      {copied ? text.history.copied : text.history.copy}
    </button>
  );
}
