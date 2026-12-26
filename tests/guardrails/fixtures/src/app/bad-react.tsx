import { useEffect, useState } from "react";

export function Bad({ id, open }: { id: string; open: boolean }) {
  if (open) useState(0);
  useEffect(() => {
    document.title = id;
  }, []);
  return (
    <div onClick={() => undefined}>
      <img src="x.png" />
    </div>
  );
}
