import { useEffect } from "react";

export function Good({ id, save }: { id: string; save: () => Promise<void> }) {
  useEffect(() => {
    document.title = id;
  }, [id]);
  const onClick = () => {
    save().catch(console.error);
  };
  return (
    <button type="button" onClick={onClick}>
      Lưu
    </button>
  );
}
