import { useEffect, useState } from "react";
import { useMessages } from "../../shared/i18n";
import { microphones, type Microphone } from "../../shared/ipc/preferences";

interface Props {
  value: Microphone | null;
  onChange: (id: string | null) => void;
}

/** ID thật không bao giờ trống. */
const DEFAULT = "";

export function MicrophoneSelect({ value, onChange }: Props) {
  const text = useMessages();
  const plugged = useMicrophones();
  // Micro đã chọn có thể vừa rút ra: vẫn hiện nó, đừng để ô trông như đang chọn cái khác.
  const missing = value && plugged && !plugged.some(({ id }) => id === value.id) ? value : null;
  const waiting = value && !plugged ? [value] : [];
  return (
    <>
      <label className="row">
        <span>{text.settings.microphone}</span>
        <select
          value={value?.id ?? DEFAULT}
          onChange={(event) => {
            onChange(event.target.value || null);
          }}
        >
          <option value={DEFAULT}>{text.settings.defaultMicrophone}</option>
          {missing && <option value={missing.id}>{text.settings.unplugged(missing.name)}</option>}
          {(plugged ?? waiting).map(({ id, name }) => (
            <option key={id} value={id}>
              {name}
            </option>
          ))}
        </select>
      </label>
      {missing && <p role="alert">{text.settings.unpluggedHint(missing.name)}</p>}
    </>
  );
}

/** `null`: chưa xem xong. Xem lại mỗi lần quay về cửa sổ, vì người dùng hay cắm micro rồi mới vào đây chọn. */
function useMicrophones(): Microphone[] | null {
  const [plugged, setPlugged] = useState<Microphone[] | null>(null);

  useEffect(() => {
    let live = true;
    const look = () => {
      microphones().then(
        (found) => {
          if (live) setPlugged(found);
        },
        () => undefined, // không xem được thì giữ danh sách cũ; lúc nói mà không có micro thì khung nổi sẽ báo
      );
    };
    look();
    addEventListener("focus", look);
    return () => {
      live = false;
      removeEventListener("focus", look);
    };
  }, []);

  return plugged;
}
