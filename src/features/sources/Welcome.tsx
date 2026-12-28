import {
  AudioLinesIcon,
  CheckIcon,
  HardDriveIcon,
  MessageSquareOffIcon,
  TriangleAlertIcon,
} from "lucide-react";
import { useId, useState } from "react";
import { useMessages } from "../../shared/i18n";
import type { ErrorCode } from "../../shared/ipc/error-codes";
import type { Change, Preferences } from "../../shared/ipc/preferences";
import { SITES, type Browser, type Site } from "../../shared/ipc/sources";
import { hostOf, siteName } from "../../shared/sites";
import { SiteLogo } from "../../shared/ui/logos";
import { placeName, placesOf, usePlaces, type Place } from "./places";
import { PlaceSelect } from "./PlaceSelect";
import "./sources.css";

interface Props {
  preferences: Preferences;
  problem: ErrorCode | null;
  change: (change: Change) => void;
}

/** Một nguồn chính và một nguồn dự phòng: trang này hỏng thì còn trang kia. */
const USUAL: readonly Site[] = ["claude", "grok"];

/** Cùng thứ tự với `welcome.facts`: giọng đi đâu, lưu ở đâu, rủi ro, không gửi tin nhắn. */
const FACT_ICONS = [AudioLinesIcon, HardDriveIcon, TriangleAlertIcon, MessageSquareOffIcon];

/** Màn hình đầu. Chưa bấm đồng ý ở đây thì engine không mở micro. */
export function Welcome({ preferences, problem, change }: Props) {
  const text = useMessages();
  const browsers = usePlaces();
  return (
    <section aria-label={text.welcome.title} className="welcome">
      <ol className="steps" aria-label={text.welcome.stepsLabel}>
        {text.welcome.steps.map((step, index) => (
          <li key={step} aria-current={index === 0 ? "step" : undefined}>
            {step}
          </li>
        ))}
      </ol>
      <h2>{text.welcome.title}</h2>
      <ul className="facts card">
        {text.welcome.facts.map((fact, index) => {
          const Icon = FACT_ICONS[index] ?? CheckIcon;
          return (
            <li key={fact}>
              <span className="fact-icon">
                <Icon />
              </span>
              <span>{fact}</span>
            </li>
          );
        })}
      </ul>
      {problem && <p role="alert">{text.errors[problem]}</p>}
      {browsers && <Choices {...{ preferences, change, browsers }} />}
    </section>
  );
}

function Choices({
  preferences,
  change,
  browsers,
}: Omit<Props, "problem"> & { browsers: Browser[] }) {
  const text = useMessages();
  const before = preferences.sources;
  const [chosen, setChosen] = useState<readonly Site[]>(
    before.length > 0 ? before.map(({ site }) => site) : USUAL,
  );
  const [place, setPlace] = useState<Place | undefined>(before[0] ?? placesOf(browsers)[0]);
  const form = useId();
  const summary = useId();

  if (!place) return <p role="alert">{text.welcome.noBrowser}</p>;
  const picked = SITES.filter((site) => chosen.includes(site));
  const names = picked.map((site) => siteName(hostOf(site))).join(", ");
  const start = () => {
    change({ kind: "setUp", value: picked.map((site) => ({ site, ...place })) });
  };
  return (
    <>
      <form
        id={form}
        className="card"
        onSubmit={(event) => {
          event.preventDefault();
          start();
        }}
      >
        <div className="where">
          <span>{text.welcome.where}</span>
          <span className="place">
            <PlaceSelect
              label={text.welcome.where}
              value={place}
              browsers={browsers}
              onChange={setPlace}
            />
          </span>
        </div>
        <fieldset>
          <legend>{text.welcome.which}</legend>
          {SITES.map((site) => (
            <label key={site}>
              <input
                type="checkbox"
                checked={chosen.includes(site)}
                onChange={(event) => {
                  const others = chosen.filter((other) => other !== site);
                  setChosen(event.target.checked ? [...others, site] : others);
                }}
              />
              <span className="box" aria-hidden="true">
                <CheckIcon />
              </span>
              <SiteLogo host={hostOf(site)} small />
              {siteName(hostOf(site))}
            </label>
          ))}
        </fieldset>
      </form>
      {/* Nút luôn trong tầm mắt; câu trên nó cho biết đang đồng ý với lựa chọn nào, dù phần chọn còn ở dưới mép. */}
      <div className="accept">
        <p id={summary} role="status" className="hint">
          {picked.length > 0
            ? text.welcome.summary(names, placeName(place, browsers))
            : text.welcome.chooseOne}
        </p>
        <button
          type="submit"
          form={form}
          className="primary"
          disabled={picked.length === 0}
          aria-describedby={summary}
        >
          {text.welcome.agree}
        </button>
      </div>
    </>
  );
}
