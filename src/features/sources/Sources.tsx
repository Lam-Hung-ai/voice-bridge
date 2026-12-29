import {
  ArrowUpIcon,
  CircleAlertIcon,
  CircleCheckIcon,
  CircleDashedIcon,
  LoaderCircleIcon,
  PuzzleIcon,
  XIcon,
  type LucideIcon,
} from "lucide-react";
import { useState } from "react";
import { useMessages } from "../../shared/i18n";
import { errorCodeOf } from "../../shared/ipc/client";
import type { SourceStatus } from "../../shared/ipc/engine-view";
import type { ErrorCode } from "../../shared/ipc/error-codes";
import type { Change, Preferences } from "../../shared/ipc/preferences";
import {
  showSource,
  SITES,
  unblockMicrophone,
  type Browser,
  type Source,
} from "../../shared/ipc/sources";
import { useEngineView } from "../../shared/ipc/use-engine-view";
import { hostOf, siteName } from "../../shared/sites";
import { SiteLogo } from "../../shared/ui/logos";
import { usePlaces } from "./places";
import { PlaceSelect } from "./PlaceSelect";
import "./sources.css";

interface Props {
  preferences: Preferences;
  change: (change: Change) => void;
}

/** Các trang chat đang dùng. Trang đầu là nguồn chính, các trang sau thay khi nó hỏng. */
export function Sources({ preferences, change }: Props) {
  const text = useMessages();
  const view = useEngineView();
  const browsers = usePlaces();
  const [problem, setProblem] = useState<ErrorCode | null>(null);
  const [removed, setRemoved] = useState<{ site: Source["site"]; before: Source[] } | null>(null);
  const { sources } = preferences;
  const states = view.kind === "running" ? view.state.sources : [];
  // Chỉ nói "đã thôi dùng" khi cài đặt đã ghi xong; ghi hỏng thì trang vẫn còn trong danh sách.
  const gone = removed && sources.every(({ site }) => site !== removed.site) ? removed : null;
  const chosen = sources.map(({ site }) => hostOf(site));
  const save = (value: Source[]) => {
    setRemoved(null); // danh sách đã đổi khác đi, hoàn tác về bản cũ không còn đúng
    change({ kind: "sources", value });
  };
  const fix = (work: Promise<null>) => {
    setProblem(null);
    work.catch((error: unknown) => {
      setProblem(errorCodeOf(error));
    });
  };

  return (
    <section aria-label={text.sources.title} className="sources">
      <h2>{text.sources.title}</h2>
      <p className="hint">{text.sources.order}</p>
      {problem && <p role="alert">{text.errors[problem]}</p>}
      <ol>
        {sources.map((source, index) => {
          const host = hostOf(source.site);
          const name = siteName(host);
          const status = states.find((state) => state.host === host)?.status;
          return (
            <li key={host} className="card">
              <SiteLogo host={host} />
              <span className="name">{name}</span>
              {browsers && (
                <span className="place">
                  <PlaceSelect
                    label={text.sources.place(name)}
                    value={source}
                    browsers={browsers}
                    onChange={(place) => {
                      save(sources.with(index, { ...source, ...place }));
                    }}
                  />
                </span>
              )}
              <span className="buttons">
                {status === "microphoneBlocked" && (
                  <button
                    type="button"
                    className="primary"
                    onClick={() => {
                      fix(unblockMicrophone(host));
                    }}
                  >
                    {text.sources.allowMicrophone}
                  </button>
                )}
                {(status === "needsSignIn" || status === "noDictation") && (
                  <button
                    type="button"
                    className={status === "needsSignIn" ? "primary" : undefined}
                    onClick={() => {
                      fix(showSource(host));
                    }}
                  >
                    {status === "needsSignIn" ? text.sources.signIn : text.sources.look}
                  </button>
                )}
                <button
                  type="button"
                  className="quiet"
                  disabled={index === 0}
                  aria-label={text.sources.moveUp(name)}
                  title={text.sources.moveUp(name)}
                  onClick={() => {
                    const others = sources.toSpliced(index, 1);
                    save(others.toSpliced(index - 1, 0, source));
                  }}
                >
                  <ArrowUpIcon />
                </button>
                <button
                  type="button"
                  className="quiet"
                  disabled={sources.length === 1}
                  aria-label={text.sources.remove(name)}
                  title={text.sources.remove(name)}
                  onClick={() => {
                    save(sources.toSpliced(index, 1));
                    setRemoved({ site: source.site, before: sources });
                  }}
                >
                  <XIcon />
                </button>
              </span>
              <Status status={status} />
            </li>
          );
        })}
        {states
          .filter(({ host }) => !chosen.includes(host))
          .map(({ host, status }) => (
            <li key={host} className="card">
              <SiteLogo host={host} />
              <span className="name">{siteName(host)}</span>
              <Status status={status} />
            </li>
          ))}
      </ol>
      {gone && (
        <p role="status" className="removed">
          {text.sources.removed(siteName(hostOf(gone.site)))}
          <button
            type="button"
            onClick={() => {
              save(gone.before);
            }}
          >
            {text.sources.undo}
          </button>
        </p>
      )}
      <Add sources={sources} browsers={browsers} save={save} />
    </section>
  );
}

const STATUS_ICONS: Record<SourceStatus, LucideIcon> = {
  closed: CircleDashedIcon,
  opening: LoaderCircleIcon,
  noExtension: PuzzleIcon,
  ready: CircleCheckIcon,
  needsSignIn: CircleAlertIcon,
  microphoneBlocked: CircleAlertIcon,
  noDictation: CircleAlertIcon,
  failing: CircleAlertIcon,
};

function Status({ status }: { status: SourceStatus | undefined }) {
  const text = useMessages();
  if (!status) return null;
  const Icon = STATUS_ICONS[status];
  return (
    <span className={`status ${status}`}>
      <Icon className={status === "opening" ? "spin" : undefined} />
      {text.sources.status[status]}
    </span>
  );
}

/** Thêm trang vào cuối, cùng chỗ với nguồn chính; ở chỗ khác thì đổi ngay trên dòng của nó. */
function Add({
  sources,
  browsers,
  save,
}: {
  sources: Source[];
  browsers: Browser[] | null;
  save: (sources: Source[]) => void;
}) {
  const text = useMessages();
  const left = SITES.filter((site) => sources.every((source) => source.site !== site));
  const [main] = sources;
  if (!browsers || !main || left.length === 0) return null;
  return (
    <p className="add">
      {left.map((site) => (
        <button
          key={site}
          type="button"
          onClick={() => {
            save([...sources, { ...main, site }]);
          }}
        >
          <SiteLogo host={hostOf(site)} small />
          {text.sources.add(siteName(hostOf(site)))}
        </button>
      ))}
    </p>
  );
}
