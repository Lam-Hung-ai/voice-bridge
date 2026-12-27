import { useState } from "react";
import { useMessages } from "../../shared/i18n";
import { errorCodeOf } from "../../shared/ipc/client";
import type { ErrorCode } from "../../shared/ipc/error-codes";
import { openPage, problemReport } from "../../shared/ipc/support";
import "./support.css";

/** Người dùng đọc hết rồi mới gửi, và tự tay gửi: trang báo lỗi ai cũng xem được. */
export function ReportProblem() {
  const text = useMessages();
  const [report, setReport] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);
  const [problem, setProblem] = useState<ErrorCode | null>(null);
  const failed = (error: unknown) => {
    setProblem(errorCodeOf(error));
  };

  const prepare = () => {
    setProblem(null);
    setCopied(false);
    problemReport().then(setReport, failed);
  };
  const send = async (shown: string) => {
    setProblem(null);
    await navigator.clipboard.writeText(shown);
    setCopied(true);
    await openPage("reportProblem");
  };

  return (
    <section aria-label={text.support.report} className="report">
      <h2>{text.support.report}</h2>
      {report === null ? (
        <button type="button" onClick={prepare}>
          {text.support.prepare}
        </button>
      ) : (
        <>
          <p>{text.support.readFirst}</p>
          <textarea readOnly rows={12} aria-label={text.support.contents} value={report} />
          <div className="actions">
            <button
              type="button"
              onClick={() => {
                send(report).catch(failed);
              }}
            >
              {text.support.copyAndOpen}
            </button>
            <button
              type="button"
              onClick={() => {
                setReport(null);
              }}
            >
              {text.support.close}
            </button>
          </div>
          {copied && <p role="status">{text.support.pasteThere}</p>}
        </>
      )}
      {problem && <p role="alert">{text.errors[problem]}</p>}
    </section>
  );
}
