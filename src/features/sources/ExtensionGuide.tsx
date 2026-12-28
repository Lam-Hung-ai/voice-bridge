import { CheckIcon, CopyIcon } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { useMessages } from "../../shared/i18n";
import { errorCodeOf } from "../../shared/ipc/client";
import type { ErrorCode } from "../../shared/ipc/error-codes";
import type { Browser, Source } from "../../shared/ipc/sources";
import { useEngineView } from "../../shared/ipc/use-engine-view";
import { hostOf } from "../../shared/sites";
import { BrowserLogo } from "../../shared/ui/logos";
import { openPage } from "../../shared/ipc/support";
import { keyOf, placeName, usePlaces, type Place } from "./places";
import "./sources.css";

/** Gói Arch và gói .deb đặt extension ở đây. Windows và macOS thì người dùng tự tải tệp zip. */
const LINUX_FOLDER = "/usr/share/voice-bridge/extension";

const ADDRESS: Record<Browser["id"], string> = {
  chrome: "chrome://extensions",
  chromium: "chrome://extensions",
  brave: "brave://extensions",
  edge: "edge://extensions",
};

interface Props {
  /** Trống thì không hiện gì. */
  places: readonly Place[];
  browsers: Browser[] | null;
}

/** Chỉ hiện khi một nguồn đã chọn được mở mà không có extension nào nối về. */
export function ExtensionSetup({ sources }: { sources: readonly Source[] }) {
  const view = useEngineView();
  const browsers = usePlaces();
  const states = view.kind === "running" ? view.state.sources : [];
  const places = sources.filter((source) =>
    states.some(({ host, status }) => host === hostOf(source.site) && status === "noExtension"),
  );
  return <ExtensionGuide places={places} browsers={browsers} />;
}

/** Trình duyệt không cho ứng dụng tự cài extension, nên chỉ cho người dùng từng bước ngay tại chỗ. */
function ExtensionGuide({ places, browsers }: Props) {
  const text = useMessages();
  const distinct = [...new Map(places.map((place) => [keyOf(place), place])).values()];
  const [first] = distinct;
  if (!first || !browsers) return null;
  const guide = text.extensionGuide;
  const where = new Intl.ListFormat(text.locale).format(
    distinct.map((place) => placeName(place, browsers)),
  );
  return (
    <section aria-label={guide.title} className="card guide">
      <h2>{guide.title}</h2>
      <p className="hint">{guide.intro}</p>
      {distinct.length > 1 && <p className="hint">{guide.eachPlace}</p>}
      <ol>
        <li>
          {guide.openAddress(where)}
          <Copyable icon={<BrowserLogo browser={first.browser} />} value={ADDRESS[first.browser]} />
        </li>
        <li>
          {guide.developerMode}
          {/* Hình vẽ lại đúng thứ cần tìm trên trang đó; câu bên trên đã nói đủ cho trình đọc màn hình. */}
          <span className="mock" aria-hidden="true">
            {guide.developerModeName}
            <span className="mock-switch" />
          </span>
          {/* Edge đặt công tắc này ở chỗ khác. */}
          {distinct.every(({ browser }) => browser !== "edge") && (
            <span className="hint">{guide.developerModeCorner}</span>
          )}
        </li>
        <li>{navigator.userAgent.includes("Linux") ? <Folder /> : <Download />}</li>
      </ol>
      <p className="hint">{guide.done}</p>
    </section>
  );
}

function Folder() {
  const text = useMessages();
  return (
    <>
      {text.extensionGuide.loadFolder}
      <span className="mock mock-button" aria-hidden="true">
        {text.extensionGuide.loadUnpackedName}
      </span>
      <Copyable value={LINUX_FOLDER} />
      <span className="hint">{text.extensionGuide.loadFolderHint}</span>
    </>
  );
}

function Download() {
  const text = useMessages();
  const [problem, setProblem] = useState<ErrorCode | null>(null);
  return (
    <>
      {text.extensionGuide.downloadZip}
      <button
        type="button"
        onClick={() => {
          setProblem(null);
          // Trang của bản phát hành mới nhất, nơi có tệp zip.
          openPage("newVersion").catch((error: unknown) => {
            setProblem(errorCodeOf(error));
          });
        }}
      >
        {text.extensionGuide.openDownload}
      </button>
      {problem && <span role="alert">{text.errors[problem]}</span>}
    </>
  );
}

function Copyable({ icon, value }: { icon?: ReactNode; value: string }) {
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

  return (
    <span className="copyable">
      {icon}
      <code>{value}</code>
      <button
        type="button"
        className="quiet"
        aria-label={copied ? text.extensionGuide.copied : text.extensionGuide.copy(value)}
        title={text.extensionGuide.copy(value)}
        onClick={() => {
          // Không chép được thì chữ vẫn bôi đen được.
          navigator.clipboard.writeText(value).then(
            () => {
              setCopied(true);
            },
            () => undefined,
          );
        }}
      >
        {copied ? <CheckIcon /> : <CopyIcon />}
      </button>
    </span>
  );
}
