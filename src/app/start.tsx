import { StrictMode, type ReactNode } from "react";
import { createRoot } from "react-dom/client";
import * as z from "zod";
import { messages, MessagesContext, type Language } from "../shared/i18n";
import { call } from "../shared/ipc/client";

/** Dựng một cửa sổ. Rust chọn ngôn ngữ, để mọi cửa sổ và khay luôn giống nhau. */
export function start(content: ReactNode) {
  const element = document.getElementById("root");
  if (!element) throw new Error("tệp HTML thiếu #root");
  const root = createRoot(element);
  const show = (language: Language) => {
    document.documentElement.lang = language;
    root.render(
      <StrictMode>
        <MessagesContext value={messages[language]}>{content}</MessagesContext>
      </StrictMode>,
    );
  };
  call("interface_language", z.enum(["vi", "en"])).then(show, () => {
    show("en"); // không hỏi được thì vẫn phải hiện ra
  });
}
