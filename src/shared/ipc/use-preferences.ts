import { useEffect, useState } from "react";
import { errorCodeOf } from "./client";
import type { ErrorCode } from "./error-codes";
import { changePreferences, followPreferences, type Change, type Preferences } from "./preferences";

/**
 * Cài đặt lúc này, và cách đổi chúng. Giao diện không tự coi là đã đổi: ô nào cũng hiện đúng giá trị Rust báo lại, nên ghi hỏng thì
 * ô tự về như cũ.
 */
export function usePreferences() {
  const [preferences, setPreferences] = useState<Preferences | null>(null);
  const [problem, setProblem] = useState<ErrorCode | null>(null);

  useEffect(
    () =>
      followPreferences(setPreferences, (error) => {
        setProblem(errorCodeOf(error));
      }),
    [],
  );

  const change = (wanted: Change) => {
    setProblem(null);
    changePreferences(wanted).catch((error: unknown) => {
      setProblem(errorCodeOf(error));
    });
  };

  return { preferences, problem, change };
}
