import type { Browser } from "../../shared/ipc/sources";
import { BrowserLogo } from "../../shared/ui/logos";
import { Select } from "../../shared/ui/Select";
import { keyOf, placeName, placesOf, type Place } from "./places";
import { ProfileAvatar } from "./ProfileAvatar";

interface Props {
  label: string;
  value: Place;
  browsers: Browser[];
  onChange: (place: Place) => void;
}

/** Trình duyệt chỉ có một tài khoản và không có ảnh thì logo trình duyệt là đủ để nhận ra. */
function PlaceIcon({ place, browsers }: { place: Place; browsers: Browser[] }) {
  const profiles = browsers.find(({ id }) => id === place.browser)?.profiles ?? [];
  const profile = profiles.find(({ directory }) => directory === place.profile);
  if (!profile || (profiles.length === 1 && !profile.hasPicture)) {
    return <BrowserLogo browser={place.browser} />;
  }
  return <ProfileAvatar browser={place.browser} profile={profile} />;
}

/** Chọn trình duyệt và tài khoản trong một danh sách. */
export function PlaceSelect({ label, value, browsers, onChange }: Props) {
  const places = placesOf(browsers);
  // Trình duyệt hay tài khoản đã chọn có thể vừa bị gỡ: vẫn hiện nó ra, đừng để ô trông như đang chọn cái khác.
  if (!places.some((place) => keyOf(place) === keyOf(value))) places.unshift(value);
  return (
    <Select
      label={label}
      value={keyOf(value)}
      options={places.map((place) => ({
        value: keyOf(place),
        label: placeName(place, browsers),
        icon: <PlaceIcon key={keyOf(place)} place={place} browsers={browsers} />,
      }))}
      onChange={(key) => {
        const chosen = places.find((place) => keyOf(place) === key);
        if (chosen) onChange(chosen);
      }}
    />
  );
}
