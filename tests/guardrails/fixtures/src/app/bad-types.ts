export function bad(raw: any, list: string[] | null) {
  return [raw as string, list!.length];
}

export function missing(state: "on" | "off") {
  switch (state) {
    case "on":
      return 1;
  }
  return 0;
}
