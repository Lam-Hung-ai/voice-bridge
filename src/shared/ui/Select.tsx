import { CSPProvider } from "@base-ui/react/csp-provider";
import { Select as Base } from "@base-ui/react/select";
import { CheckIcon, ChevronDownIcon } from "lucide-react";
import type { ReactNode } from "react";
import "./select.css";

export interface Option<Value extends string> {
  value: Value;
  label: string;
  icon?: ReactNode;
}

interface Props<Value extends string> {
  /** Tên cho trình đọc màn hình; chữ hiện cạnh ô là việc của nơi dùng. */
  label: string;
  value: Value;
  options: readonly Option<Value>[];
  onChange: (value: Value) => void;
}

/**
 * Danh sách thả xuống vẽ trong trang. `<select>` của HTML mở menu của GTK, CSS không sửa được.
 * `disableStyleElements`: CSP cấm thẻ `<style>` chèn lúc chạy, kiểu của danh sách nằm ở `select.css`.
 */
export function Select<Value extends string>({ label, value, options, onChange }: Props<Value>) {
  const chosen = options.find((option) => option.value === value);
  return (
    <CSPProvider disableStyleElements>
      <Base.Root
        value={value}
        modal={false}
        onValueChange={(next) => {
          const found = options.find((option) => option.value === next);
          if (found) onChange(found.value);
        }}
      >
        <Base.Trigger className="select" aria-label={label}>
          {chosen?.icon}
          <span className="select-value">{chosen?.label}</span>
          <Base.Icon className="select-chevron">
            <ChevronDownIcon />
          </Base.Icon>
        </Base.Trigger>
        <Base.Portal>
          <Base.Positioner
            className="select-positioner"
            sideOffset={4}
            align="end"
            alignItemWithTrigger={false}
          >
            <Base.Popup className="select-popup">
              <Base.List>
                {options.map((option) => (
                  <Base.Item key={option.value} value={option.value} className="select-item">
                    {option.icon}
                    <Base.ItemText className="select-value">{option.label}</Base.ItemText>
                    <Base.ItemIndicator className="select-check">
                      <CheckIcon />
                    </Base.ItemIndicator>
                  </Base.Item>
                ))}
              </Base.List>
            </Base.Popup>
          </Base.Positioner>
        </Base.Portal>
      </Base.Root>
    </CSPProvider>
  );
}
