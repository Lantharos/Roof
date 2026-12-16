import { createEffect, createSignal, quit, untrack } from "@lantharos/adler";

import { Dialog } from "../dialog.tsx";
import { accessParts } from "./access.tsx";
import { passwordParts } from "./password.tsx";
import { appPicture, iconOf, updates, type KeyringPrompt } from "./request.ts";

/**
 * A prompt Luft Keyring or luft-pinentry is waiting on. It stays up while
 * the program checks what was entered, and asks again or closes as it says.
 */
export function Keyring(props: { prompt: KeyringPrompt }) {
  const { prompt } = props;
  const [request, setRequest] = createSignal(prompt.request);
  const [measured, setMeasured] = createSignal(prompt.measured);
  const [score, setScore] = createSignal(0);
  const [retries, setRetries] = createSignal(0);

  createEffect(() => {
    const update = updates();
    if (!update) return;
    untrack(() => {
      if ("close" in update) return quit();
      if ("score" in update) return setScore(update.score);
      setRequest(update.retry.request);
      setMeasured(update.retry.measured);
      setScore(0);
      setRetries(retries() + 1);
    });
  });

  const parts = prompt.shown === "access" ? accessParts(prompt.request) : passwordParts(request, measured, score, retries);
  const picture = appPicture(prompt.request);
  return (
    <Dialog
      icon={iconOf(prompt.request)}
      picture={picture ? <image class="size-11 mb-2" src={picture} fit="contain" /> : undefined}
      title={prompt.request.title ?? ""}
      description={prompt.request.body}
      size="roomy"
      dismiss={quit}
      choices={parts.choices}
    >
      {parts.body}
    </Dialog>
  );
}
