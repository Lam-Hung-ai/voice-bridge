import * as z from "zod";
import { follow } from "./client";

const languageSchema = z.enum(["vi", "en"]);

/** Ngôn ngữ thật sự hiện ra, sau khi đã xét cài đặt và hệ điều hành. */
export const followLanguage = (
  onLanguage: (language: z.infer<typeof languageSchema>) => void,
  onError: (error: unknown) => void,
) =>
  follow(
    { command: "interface_language", event: "interface-language", schema: languageSchema },
    onLanguage,
    onError,
  );
