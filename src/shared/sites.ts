import type { Site } from "./ipc/sources";

const KNOWN: Readonly<Record<Site, { host: string; name: string }>> = {
  claude: { host: "claude.ai", name: "Claude" },
  grok: { host: "grok.com", name: "Grok" },
  chatgpt: { host: "chatgpt.com", name: "ChatGPT" },
  gemini: { host: "gemini.google.com", name: "Gemini" },
};

export const hostOf = (site: Site) => KNOWN[site].host;

/** Tên người dùng quen gọi; trang lạ thì hiện nguyên địa chỉ. */
export const siteName = (host: string) =>
  Object.values(KNOWN).find((site) => site.host === host)?.name ?? host;
