import { useEffect, useState } from "react";
import { browserChoices, type Browser, type Source } from "../../shared/ipc/sources";

/** Nơi người dùng đã đăng nhập: một trình duyệt và một tài khoản, gộp thành một lựa chọn. */
export type Place = Pick<Source, "browser" | "profile">;

const BROWSERS: Record<Browser["id"], string> = {
  chrome: "Chrome",
  chromium: "Chromium",
  brave: "Brave",
  edge: "Edge",
};

/** `null`: chưa tìm xong. Trống: máy không có trình duyệt nào dùng được. */
export function usePlaces(): Browser[] | null {
  const [browsers, setBrowsers] = useState<Browser[] | null>(null);

  useEffect(() => {
    let live = true;
    const show = (found: Browser[]) => {
      if (live) setBrowsers(found);
    };
    browserChoices().then(show, () => {
      show([]);
    });
    return () => {
      live = false;
    };
  }, []);

  return browsers;
}

export const placesOf = (browsers: Browser[]): Place[] =>
  browsers.flatMap(({ id, profiles }) =>
    profiles.map(({ directory }) => ({ browser: id, profile: directory })),
  );

/** "Chrome · Cá nhân". Trình duyệt chỉ có một tài khoản thì chỉ cần tên trình duyệt. */
export function placeName(place: Place, browsers: Browser[]): string {
  const browser = BROWSERS[place.browser];
  const profiles = browsers.find(({ id }) => id === place.browser)?.profiles ?? [];
  const profile = profiles.find(({ directory }) => directory === place.profile);
  if (profile && profiles.length === 1) return browser;
  return `${browser} · ${profile?.name || place.profile}`;
}

export const keyOf = ({ browser, profile }: Place) => `${browser}/${profile}`;
