import { useState } from "react";
import { useMessages } from "../../shared/i18n";
import type { ErrorCode } from "../../shared/ipc/error-codes";
import type { Change, Preferences } from "../../shared/ipc/preferences";
import { SITES, type Browser, type Site } from "../../shared/ipc/sources";
import { hostOf, siteName } from "../../shared/sites";
import { placesOf, usePlaces, type Place } from "./places";
import { PlaceSelect } from "./PlaceSelect";
import "./sources.css";

interface Props {
  preferences: Preferences;
  problem: ErrorCode | null;
  change: (change: Change) => void;
}

/** Một nguồn chính và một nguồn dự phòng: trang này hỏng thì còn trang kia. */
const USUAL: readonly Site[] = ["claude", "grok"];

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
        {text.welcome.facts.map((fact) => (
          <li key={fact}>{fact}</li>
        ))}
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

  if (!place) return <p role="alert">{text.welcome.noBrowser}</p>;
  const start = () => {
    const sources = SITES.filter((site) => chosen.includes(site));
    change({ kind: "setUp", value: sources.map((site) => ({ site, ...place })) });
  };
  return (
    <form
      className="card"
      onSubmit={(event) => {
        event.preventDefault();
        start();
      }}
    >
      <label className="where">
        <span>{text.welcome.where}</span>
        <PlaceSelect
          label={text.welcome.where}
          value={place}
          browsers={browsers}
          onChange={setPlace}
        />
      </label>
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
            {siteName(hostOf(site))}
          </label>
        ))}
      </fieldset>
      <button type="submit" className="primary" disabled={chosen.length === 0}>
        {text.welcome.agree}
      </button>
    </form>
  );
}
