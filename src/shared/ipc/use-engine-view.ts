import { useEffect, useState } from "react";
import { followEngine, type EngineView } from "./engine-view";

/** Trạng thái engine lúc này, vẽ lại mỗi khi nó đổi. */
export function useEngineView(): EngineView {
  const [view, setView] = useState<EngineView>({ kind: "starting" });

  useEffect(
    () =>
      followEngine(setView, () => {
        setView({ kind: "stopped", code: "INTERNAL" });
      }),
    [],
  );

  return view;
}
