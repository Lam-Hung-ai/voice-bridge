import type { Browser } from "../../shared/ipc/sources";
import { BrowserLogo } from "../../shared/ui/logos";
import { Select } from "../../shared/ui/Select";
import { keyOf, placeName, placesOf, type Place } from "./places";

interface Props {
  label: string;
  value: Place;
  browsers: Browser[];
  onChange: (place: Place) => void;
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
        icon: <BrowserLogo browser={place.browser} />,
      }))}
      onChange={(key) => {
        const chosen = places.find((place) => keyOf(place) === key);
        if (chosen) onChange(chosen);
      }}
    />
  );
}
