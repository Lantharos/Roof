export type Way = "password" | "fingerprint" | "security-key" | "smart-card" | "recovery-key";

const PASSWORD_QUESTIONS = ["Password:", "Password: "];
const QUESTIONS: Record<string, string> = {
  "Security key PIN: ": "Security key PIN",
  "Smart card PIN: ": "Smart card PIN",
  "Recovery key: ": "Recovery key",
};
const MESSAGES: Record<string, string> = {
  "Plug in your security key": "Plug in your security key",
  "Touch your security key": "Touch your security key",
  "Insert your smart card": "Insert your smart card",
  "Password sign-in is back on": "Password sign-in is back on. Enter your password.",
  "Password sign-in is turned off": "Password sign-in is turned off",
  "Wrong PIN": "That PIN didn’t work",
  "The PIN is blocked": "The PIN is blocked after too many wrong tries",
  "This isn't set up for this account": "This isn’t set up for your account",
  "That isn't this computer's recovery key": "That isn’t this computer’s recovery key",
  "Security keys and smart cards only work at the computer itself": "Security keys and smart cards only work at the computer itself",
};
const WAITING: Record<string, string> = {
  "Plug in your security key": "security-key",
  "Touch your security key": "security-key",
  "Insert your smart card": "id-card",
};
const FIELD_HINTS: Partial<Record<Way, string>> = {
  "security-key": "Security key PIN",
  "smart-card": "Smart card PIN",
  "recovery-key": "Recovery key",
};
const SWITCHES: Record<Way, string> = {
  "security-key": "Use security key",
  "smart-card": "Use smart card",
  fingerprint: "Use fingerprint",
  password: "Use password instead",
  "recovery-key": "Lost your key?",
};

export const WAYS: Way[] = ["password", "fingerprint", "security-key", "smart-card", "recovery-key"];
export const isWay = (way: string): way is Way => (WAYS as string[]).includes(way);
export const isPasswordQuestion = (question: string) => PASSWORD_QUESTIONS.includes(question);
export const isKnownMessage = (text: string) => text in MESSAGES;
export const messageText = (text: string) => MESSAGES[text] ?? text;
export const waitingIcon = (text: string): string | undefined => WAITING[text];
export const fieldHint = (way: Way) => FIELD_HINTS[way] ?? "Password";
export const switchLabel = (way: Way, fingerprintUnavailable: boolean) =>
  way === "fingerprint" && fingerprintUnavailable ? "Try fingerprint again" : SWITCHES[way];

export function questionHint(question: string): string {
  if (isPasswordQuestion(question)) return "Password";
  return QUESTIONS[question] ?? question.replace(/[:：] *$/, "").trim();
}
