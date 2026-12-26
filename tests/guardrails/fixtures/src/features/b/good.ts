import { ping } from "../../shared/ipc/good";
import { a } from "../a";

export async function good(): Promise<string> {
  await ping();
  return a;
}
