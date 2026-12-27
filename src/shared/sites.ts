const NAMES: Readonly<Record<string, string>> = {
  "claude.ai": "Claude",
  "grok.com": "Grok",
  "chatgpt.com": "ChatGPT",
  "gemini.google.com": "Gemini",
};

/** Tên người dùng quen gọi; trang lạ thì hiện nguyên địa chỉ. */
export const siteName = (host: string) => NAMES[host] ?? host;
