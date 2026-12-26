import type { One } from "./bad-type-cycle-1";

export type Two = { one?: One };
