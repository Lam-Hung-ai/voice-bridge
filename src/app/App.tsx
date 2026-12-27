import { EngineStatus } from "../features/engine-status";
import { History } from "../features/history";
import { Settings } from "../features/settings";
import { Sources, Welcome } from "../features/sources";
import { useMessages } from "../shared/i18n";
import { usePreferences } from "../shared/ipc/use-preferences";

export function App() {
  const text = useMessages();
  const { preferences, problem, change } = usePreferences();
  return (
    <main>
      <h1>Voice bridge</h1>
      {!preferences && problem && <p role="alert">{text.errors[problem]}</p>}
      {preferences && !preferences.setUp && <Welcome {...{ preferences, problem, change }} />}
      {preferences?.setUp && (
        <>
          <EngineStatus />
          <Sources {...{ preferences, change }} />
          <Settings {...{ preferences, problem, change }} />
          <History />
        </>
      )}
    </main>
  );
}
