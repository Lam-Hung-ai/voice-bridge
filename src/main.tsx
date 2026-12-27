import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import * as z from "zod";
import { App } from "./app/App";
import "./app/app.css";
import type { Language } from "./shared/i18n";
import { call } from "./shared/ipc/client";

const element = document.getElementById("root");
if (!element) throw new Error("index.html thiếu #root");
const root = createRoot(element);

function start(language: Language) {
  document.documentElement.lang = language;
  root.render(
    <StrictMode>
      <App language={language} />
    </StrictMode>,
  );
}

// Rust chọn ngôn ngữ, để cửa sổ và khay luôn giống nhau. Không hỏi được thì vẫn phải hiện ra.
call("interface_language", z.enum(["vi", "en"])).then(start, () => {
  start("en");
});
