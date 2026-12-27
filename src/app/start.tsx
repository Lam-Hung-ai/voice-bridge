import { StrictMode, type ReactNode } from "react";
import { createRoot } from "react-dom/client";
import { messages, MessagesContext, type Language } from "../shared/i18n";
import { followLanguage } from "../shared/ipc/language";

/** Dựng một cửa sổ. Rust chọn ngôn ngữ, để mọi cửa sổ và khay luôn giống nhau, kể cả khi người dùng vừa đổi. */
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
  followLanguage(show, () => {
    show("en"); // không hỏi được thì vẫn phải hiện ra
  });
}
