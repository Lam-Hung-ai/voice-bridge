import type { Two } from "./bad-type-cycle-2";

export type One = { two?: Two };
