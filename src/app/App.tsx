import { EngineStatus } from "../features/engine-status";
import { messages, MessagesContext, type Language } from "../shared/i18n";

export function App({ language }: { language: Language }) {
  return (
    <MessagesContext value={messages[language]}>
      <main>
        <h1>Voice bridge</h1>
        <EngineStatus />
      </main>
    </MessagesContext>
  );
}
