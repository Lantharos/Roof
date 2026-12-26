import { t } from "../i18n/index.ts";

export type Way = "password" | "fingerprint" | "security-key" | "smart-card" | "recovery-key";

const PASSWORD_QUESTIONS = ["Password:", "Password: "];
const RECOVERY_QUESTION = "Recovery key: ";
export const isRecoveryQuestion = (text: string) => /recovery key: $/i.test(text);
/** Whether a question is one of Luft's own steps rather than a field to fill in. */
export const isStep = (text: string) => /^luft-\w+:/.test(text);
const PASSWORD_FIELD = "auth-prompt-password";
const QUESTION_FIELDS: Record<string, string> = {
  "Security key PIN: ": "auth-prompt-key-pin",
  "Smart card PIN: ": "auth-prompt-card-pin",
  [RECOVERY_QUESTION]: "auth-prompt-recovery-key",
};
const MESSAGES: Record<string, string> = {
  "Finish setting up your encrypted home": "auth-prompt-activate-home",
  "That isn't your personal recovery key": "auth-prompt-wrong-personal-key",
  "Everyone must save a recovery key before trusted startup can be enabled.": "auth-prompt-waiting-for-recovery",
  "An administrator must sign in to enable trusted startup.": "auth-prompt-startup-admin",
  "Trusted startup is unavailable. Check Secure Boot and the TPM.": "auth-prompt-startup-unavailable",
  "That isn't your password": "auth-prompt-wrong-password",
  "Something went wrong. Try again.": "auth-prompt-failed",
  "Startup could not be verified": "auth-prompt-startup-recovery",
  "Plug in your security key": "auth-prompt-plug-in-key",
  "Touch your security key": "auth-prompt-touch-key",
  "Insert your smart card": "auth-prompt-insert-card",
  "Password sign-in is back on": "auth-prompt-password-back",
  "Password sign-in is turned off": "auth-prompt-password-off",
  "The PIN is blocked": "auth-prompt-pin-blocked",
  "This isn't set up for this account": "auth-prompt-not-enrolled",
  "That isn't this computer's recovery key": "auth-prompt-wrong-recovery-key",
  "Security keys and smart cards only work at the computer itself": "auth-prompt-not-here",
};
const WAITING: Record<string, string> = {
  "Plug in your security key": "security-key",
  "Touch your security key": "security-key",
  "Insert your smart card": "id-card",
};
const WAY_FIELDS: Record<string, string> = {
  "security-key": "auth-prompt-key-pin",
  "smart-card": "auth-prompt-card-pin",
  "recovery-key": "auth-prompt-recovery-key",
};
const WRONG_ANSWERS = ["Wrong PIN"];
const SWITCH_ICONS: Record<Way, string> = {
  password: "dialog-password",
  fingerprint: "fingerprint",
  "security-key": "security-key",
  "smart-card": "id-card",
  "recovery-key": "key-round",
};

export const WAYS: Way[] = ["password", "fingerprint", "security-key", "smart-card", "recovery-key"];
export const isWay = (way: string): way is Way => (WAYS as string[]).includes(way);
export const isPasswordQuestion = (question: string) => PASSWORD_QUESTIONS.includes(question);
const PASSWORD_DELAY = /^Try again in (\d+) seconds?$/;
const HOME_FAILED = /^Your files couldn't be opened: (.+)$/s;
export const isKnownMessage = (text: string) => text in MESSAGES || PASSWORD_DELAY.test(text) || HOME_FAILED.test(text);
export function messageText(text: string) {
  const delay = PASSWORD_DELAY.exec(text);
  if (delay) return t("auth-prompt-password-delay", { seconds: Number(delay[1]) });
  const failure = HOME_FAILED.exec(text);
  if (failure) return t("auth-prompt-home-failed", { reason: failure[1]! });
  return text in MESSAGES ? t(MESSAGES[text]!) : text;
}
export const waitingIcon = (text: string): string | undefined => WAITING[text];
const OWN_FIELDS = new Set([PASSWORD_FIELD, ...Object.values(QUESTION_FIELDS)]);
/** The field a way asks with first, as the message that names it. */
export const fieldFor = (way: string) => WAY_FIELDS[way] ?? PASSWORD_FIELD;
/** What a field asks for, in the language shown. */
export const fieldHint = (field: string) => (OWN_FIELDS.has(field) ? t(field) : field);
export const switchIcon = (way: Way) => SWITCH_ICONS[way];
export const isWrongAnswer = (text: string) => WRONG_ANSWERS.includes(text);
export const needsStartupRecovery = (text: string) =>
  MESSAGES[text] === "auth-prompt-startup-recovery" || MESSAGES[text] === "auth-prompt-activate-home";
export const bringsPasswordBack = (text: string) =>
  MESSAGES[text] === "auth-prompt-password-back";

/** The field a question is answered in: one of Luft's own, or the question itself when another module asks it. */
export const questionField = (question: string): string =>
  isPasswordQuestion(question) ? PASSWORD_FIELD : (QUESTION_FIELDS[question] ?? question.replace(/[:：] *$/, "").trim());
