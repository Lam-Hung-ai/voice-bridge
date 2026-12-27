import { EngineStatus } from "../features/engine-status";
import { History } from "../features/history";

export function App() {
  return (
    <main>
      <h1>Voice bridge</h1>
      <EngineStatus />
      <History />
    </main>
  );
}
