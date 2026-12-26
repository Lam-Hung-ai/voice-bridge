import { invoke } from "@tauri-apps/api/core";

export const ping = () => invoke<unknown>("ping");
