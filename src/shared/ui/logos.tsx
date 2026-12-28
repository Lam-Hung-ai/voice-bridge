import { GlobeIcon } from "lucide-react";
import type { Browser } from "../ipc/sources";
import { hostOf } from "../sites";
// `no-inline`: CSP chỉ cho ảnh từ chính ứng dụng, ảnh bị nhúng thành `data:` sẽ không hiện.
import app from "./logos/app.svg?no-inline";
import brave from "./logos/brave.svg?no-inline";
import chatgpt from "./logos/chatgpt.svg?no-inline";
import chrome from "./logos/chrome.svg?no-inline";
import chromium from "./logos/chromium.svg?no-inline";
import claude from "./logos/claude.svg?no-inline";
import edge from "./logos/edge.svg?no-inline";
import gemini from "./logos/gemini.svg?no-inline";
import grok from "./logos/grok.svg?no-inline";
import "./logos.css";

const SITE_LOGOS = new Map([
  [hostOf("claude"), claude],
  [hostOf("grok"), grok],
  [hostOf("chatgpt"), chatgpt],
  [hostOf("gemini"), gemini],
]);

const BROWSER_LOGOS: Record<Browser["id"], string> = { chrome, chromium, brave, edge };

/** Logo chỉ để nhận mặt cho nhanh, tên luôn đứng cạnh, nên `alt` để trống. Trang lạ thì hiện quả địa cầu. */
export function SiteLogo({ host, small }: { host: string; small?: boolean }) {
  const source = SITE_LOGOS.get(host);
  return (
    <span className={small ? "logo small" : "logo"}>
      {source ? <img src={source} alt="" /> : <GlobeIcon />}
    </span>
  );
}

export function BrowserLogo({ browser }: { browser: Browser["id"] }) {
  return <img className="browser-logo" src={BROWSER_LOGOS[browser]} alt="" />;
}

export function AppLogo() {
  return <img className="app-logo" src={app} alt="" />;
}
