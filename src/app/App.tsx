import { EngineStatus } from "../features/engine-status";
import { History } from "../features/history";
import { Settings } from "../features/settings";

export function App() {
  return (
    <main>
      <h1>Voice bridge</h1>
      <EngineStatus />
      <Settings />
      <History />
    </main>
  );
}
