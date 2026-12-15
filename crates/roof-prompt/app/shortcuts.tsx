import { app, post } from "@lantharos/adler";

import { Dialog } from "./dialog.tsx";
import type { ShortcutsPrompt } from "./feeds.ts";

function who(prompt: ShortcutsPrompt): string {
  const name = prompt.appId && app(prompt.appId).name;
  if (name) return name;
  return prompt.title ? `the app showing “${prompt.title}”` : "the app";
}

export function Shortcuts(props: { prompt: ShortcutsPrompt }) {
  const answer = (allow: boolean) => post("answer", { allow });
  return (
    <Dialog
      icon="input-keyboard"
      title="Send all keyboard shortcuts to this app?"
      description={`Luft’s own shortcuts won’t work while ${who(props.prompt)} has them. Press Super+Esc to get them back.`}
      choices={[
        { label: "Don’t allow", pick: () => answer(false) },
        { label: "Allow", pick: () => answer(true) },
      ]}
    />
  );
}
