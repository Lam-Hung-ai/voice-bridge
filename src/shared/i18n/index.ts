import { createContext, useContext } from "react";
import { messages, type Messages } from "./messages";

export { messages, type Language } from "./messages";

export const MessagesContext = createContext<Messages>(messages.en);

export const useMessages = () => useContext(MessagesContext);
