import { useRef, type KeyboardEvent, type ReactNode } from "react";

export interface Tab<Id extends string> {
  id: Id;
  name: string;
  icon: ReactNode;
  content: ReactNode;
}

/** Phần mới bắt đầu từ đầu của nó, không giữ chỗ đang cuộn dở của phần trước. */
const toTop = () => {
  document.documentElement.scrollTop = 0;
};

interface Props<Id extends string> {
  label: string;
  tabs: readonly Tab<Id>[];
  chosen: Id;
  onChoose: (id: Id) => void;
}

/** Mọi phần đều được dựng sẵn, chỉ ẩn đi: chuyển qua lại không mất chữ đang nói thử, không phải đọc lại. */
export function Tabs<Id extends string>({ label, tabs, chosen, onChoose }: Props<Id>) {
  const buttons = useRef(new Map<Id, HTMLButtonElement>());
  const current = tabs.some(({ id }) => id === chosen) ? chosen : tabs[0]?.id;

  const choose = (id: Id) => {
    if (id !== current) toTop();
    onChoose(id);
  };

  const move = (event: KeyboardEvent) => {
    const step = event.key === "ArrowRight" ? 1 : event.key === "ArrowLeft" ? -1 : 0;
    if (!step) return;
    event.preventDefault();
    const at = tabs.findIndex(({ id }) => id === current);
    const next = tabs.at((at + step) % tabs.length);
    if (!next) return;
    choose(next.id);
    buttons.current.get(next.id)?.focus();
  };

  return (
    <>
      <div role="tablist" aria-label={label} className="tabs">
        {tabs.map(({ id, name, icon }) => (
          <button
            key={id}
            ref={(button) => {
              if (button) buttons.current.set(id, button);
              else buttons.current.delete(id);
            }}
            type="button"
            role="tab"
            id={`tab-${id}`}
            aria-controls={`panel-${id}`}
            aria-selected={id === current}
            tabIndex={id === current ? 0 : -1}
            onClick={() => {
              choose(id);
            }}
            onKeyDown={move}
          >
            {icon}
            {name}
          </button>
        ))}
      </div>
      {tabs.map(({ id, content }) => (
        <div
          key={id}
          role="tabpanel"
          id={`panel-${id}`}
          aria-labelledby={`tab-${id}`}
          hidden={id !== current}
        >
          {content}
        </div>
      ))}
    </>
  );
}
