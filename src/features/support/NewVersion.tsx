import { useEffect, useState } from "react";
import { useMessages } from "../../shared/i18n";
import { errorCodeOf } from "../../shared/ipc/client";
import type { ErrorCode } from "../../shared/ipc/error-codes";
import { followNewVersion, openPage } from "../../shared/ipc/support";
import "./support.css";

/** Chỉ hiện khi có bản mới. Không hỏi được thì im lặng: người dùng không làm gì được với chuyện đó. */
export function NewVersion() {
  const text = useMessages();
  const [version, setVersion] = useState<string | null>(null);
  const [problem, setProblem] = useState<ErrorCode | null>(null);
  useEffect(() => followNewVersion(setVersion, () => undefined), []);
  if (!version) return null;
  return (
    <div role="status" className="new-version">
      <span>{text.support.newVersion(version)}</span>
      <button
        type="button"
        onClick={() => {
          setProblem(null);
          openPage("newVersion").catch((error: unknown) => {
            setProblem(errorCodeOf(error));
          });
        }}
      >
        {text.support.getIt}
      </button>
      {problem && <p role="alert">{text.errors[problem]}</p>}
    </div>
  );
}
