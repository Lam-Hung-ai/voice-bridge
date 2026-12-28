import { useId } from "react";
import { useMessages } from "../../shared/i18n";
import "./settings.css";

/** Chỗ nói thử ngay trong cửa sổ này. Chữ gõ vào đây không đi đâu cả. */
export function TryIt({ talkKey }: { talkKey: string }) {
  const text = useMessages();
  const id = useId();
  return (
    <div className="card try-it">
      <label htmlFor={id}>{text.settings.tryIt}</label>
      <textarea id={id} rows={3} placeholder={text.settings.tryItHint(talkKey)} />
    </div>
  );
}
