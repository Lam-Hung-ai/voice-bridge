import { HistoryIcon, HouseIcon, SettingsIcon } from "lucide-react";
import { useState } from "react";
import { EngineStatus } from "../features/engine-status";
import { History } from "../features/history";
import { Settings, TryIt } from "../features/settings";
import { ExtensionSetup, Sources, Welcome } from "../features/sources";
import { NewVersion, ReportProblem } from "../features/support";
import { useMessages } from "../shared/i18n";
import type { Change, Preferences } from "../shared/ipc/preferences";
import type { ErrorCode } from "../shared/ipc/error-codes";
import { useEngineView } from "../shared/ipc/use-engine-view";
import { usePreferences } from "../shared/ipc/use-preferences";
import { AppLogo } from "../shared/ui/logos";
import { Tabs } from "./Tabs";

export function App() {
  const text = useMessages();
  const { preferences, problem, change } = usePreferences();
  return (
    <main>
      <h1>
        <AppLogo />
        Voice bridge
      </h1>
      <NewVersion />
      {!preferences && problem && <p role="alert">{text.errors[problem]}</p>}
      {preferences && !preferences.setUp && (
        <>
          <Welcome {...{ preferences, problem, change }} />
          <ReportProblem />
        </>
      )}
      {preferences?.setUp && <Ready {...{ preferences, problem, change }} />}
    </main>
  );
}

interface ReadyProps {
  preferences: Preferences;
  problem: ErrorCode | null;
  change: (change: Change) => void;
}

/** Đã qua màn hình đầu: việc hằng ngày ở trang chính, phần ít đụng tới ở hai tab sau. */
function Ready({ preferences, problem, change }: ReadyProps) {
  const text = useMessages();
  const view = useEngineView();
  const [tab, setTab] = useState<"home" | "history" | "settings">("home");
  const keepsHistory = view.kind === "running" && view.state.history !== null;
  return (
    <Tabs
      label={text.tabsLabel}
      chosen={tab}
      onChoose={setTab}
      tabs={[
        {
          id: "home",
          name: text.tabs.home,
          icon: <HouseIcon />,
          content: (
            <>
              <EngineStatus />
              <ExtensionSetup sources={preferences.sources} />
              <TryIt talkKey={preferences.talkKey} />
              {tab === "home" && problem && <p role="alert">{text.errors[problem]}</p>}
              <Sources {...{ preferences, change }} />
            </>
          ),
        },
        ...(keepsHistory
          ? [
              {
                id: "history" as const,
                name: text.tabs.history,
                icon: <HistoryIcon />,
                content: <History />,
              },
            ]
          : []),
        {
          id: "settings",
          name: text.tabs.settings,
          icon: <SettingsIcon />,
          content: (
            <>
              <Settings
                {...{ preferences, change }}
                problem={tab === "settings" ? problem : null}
              />
              <ReportProblem />
            </>
          ),
        },
      ]}
    />
  );
}
