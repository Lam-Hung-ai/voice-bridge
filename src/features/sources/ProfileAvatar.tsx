import { useEffect, useRef, useState } from "react";
import { profilePicture, type Browser, type Profile } from "../../shared/ipc/sources";
import { BrowserLogo } from "../../shared/ui/logos";
import "./sources.css";

/** Cạnh của ảnh, khớp với `.avatar` trong `sources.css`. */
const SIZE = 24;

// Một profile chỉ hỏi ảnh một lần cho mọi chỗ hiện nó. Khóa là chính đối tượng, nên đi cùng danh sách vừa đọc.
const pictures = new WeakMap<Profile, Promise<ImageBitmap | null>>();

function pictureOf(browser: Browser["id"], profile: Profile): Promise<ImageBitmap | null> {
  let picture = pictures.get(profile);
  if (!picture) {
    picture = profilePicture(browser, profile.directory)
      .then((bytes) =>
        bytes.byteLength > 0 ? createImageBitmap(new Blob([bytes], { type: "image/png" })) : null,
      )
      // Ảnh hỏng hay không đọc được thì vẫn còn chữ cái đầu.
      .catch(() => null);
    pictures.set(profile, picture);
  }
  return picture;
}

/**
 * Ảnh đại diện của profile, logo trình duyệt nhỏ ở góc. Không có ảnh thì vẽ chữ cái đầu bằng màu của profile.
 * Ảnh vẽ lên `<canvas>` từ byte, không tải qua địa chỉ nào, nên CSP giữ nguyên.
 */
export function ProfileAvatar({ browser, profile }: { browser: Browser["id"]; profile: Profile }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const [drawn, setDrawn] = useState<Profile | null>(null);
  const pixels = Math.round(SIZE * window.devicePixelRatio);

  useEffect(() => {
    if (!profile.hasPicture) return;
    let live = true;
    void pictureOf(browser, profile).then((picture) => {
      const context = canvas.current?.getContext("2d");
      if (!live || !picture || !context) return;
      context.imageSmoothingQuality = "high";
      context.clearRect(0, 0, pixels, pixels);
      context.drawImage(picture, 0, 0, pixels, pixels);
      setDrawn(profile);
    });
    return () => {
      live = false;
    };
  }, [browser, profile, pixels]);

  const [initial = ""] = profile.name || profile.directory;
  const { colors } = profile;
  return (
    <span className="avatar" aria-hidden="true">
      <canvas ref={canvas} width={pixels} height={pixels} hidden={drawn !== profile} />
      {drawn !== profile && (
        <span
          className="initial"
          style={colors ? { background: colors.background, color: colors.text } : undefined}
        >
          {initial.toLocaleUpperCase()}
        </span>
      )}
      <BrowserLogo browser={browser} />
    </span>
  );
}
