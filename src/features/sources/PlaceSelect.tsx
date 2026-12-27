import type { Browser } from "../../shared/ipc/sources";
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
    <select
      aria-label={label}
      value={keyOf(value)}
      onChange={(event) => {
        const chosen = places.find((place) => keyOf(place) === event.target.value);
        if (chosen) onChange(chosen);
      }}
    >
      {places.map((place) => (
        <option key={keyOf(place)} value={keyOf(place)}>
          {placeName(place, browsers)}
        </option>
      ))}
    </select>
  );
}
