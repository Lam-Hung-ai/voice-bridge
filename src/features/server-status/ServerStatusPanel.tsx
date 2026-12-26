import { useEffect, useState } from "react";
import { getServerStatus, type ServerStatus, type Source } from "./server-status-api";

type View =
  | { status: "loading" }
  | { status: "loaded"; server: ServerStatus }
  | { status: "failed"; message: string };

export function ServerStatusPanel() {
  const [view, setView] = useState<View>({ status: "loading" });
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let current = true;
    getServerStatus().then(
      (server) => {
        if (current) setView({ status: "loaded", server });
      },
      (e: unknown) => {
        if (current) setView({ status: "failed", message: e instanceof Error ? e.message : "Lỗi" });
      },
    );
    return () => {
      current = false;
    };
  }, [attempt]);

  function refresh() {
    setView({ status: "loading" });
    setAttempt((n) => n + 1);
  }

  return (
    <section aria-label="Trạng thái server">
      <Body view={view} />
      <button type="button" onClick={refresh} disabled={view.status === "loading"}>
        Kiểm tra lại
      </button>
    </section>
  );
}

function Body({ view }: { view: View }) {
  switch (view.status) {
    case "loading":
      return <p role="status">Đang hỏi server…</p>;
    case "failed":
      return <p role="alert">{view.message}</p>;
    case "loaded":
      return <Loaded server={view.server} />;
  }
}

function Loaded({ server }: { server: ServerStatus }) {
  if (!server.extensionConnected) return <p role="alert">Tiện ích Chrome chưa kết nối</p>;
  return (
    <>
      <p role="status">{activity(server)}</p>
      {server.sources.length === 0 ? (
        <p>Chưa mở trang chat nào</p>
      ) : (
        <ul>
          {server.sources.map((s) => (
            <SourceRow key={s.host} source={s} />
          ))}
        </ul>
      )}
    </>
  );
}

function activity({ recording, processing }: ServerStatus) {
  if (recording) return "Đang nghe";
  return processing ? "Đang chuyển thành chữ" : "Server đang chạy";
}

function SourceRow({ source }: { source: Source }) {
  const ready = source.state === "ready";
  return (
    <li>
      <span>{source.host}</span>
      <span className={ready ? "ready" : "no-dictation"}>
        {ready ? "Sẵn sàng" : "Không thấy nút đọc chính tả"}
      </span>
    </li>
  );
}
