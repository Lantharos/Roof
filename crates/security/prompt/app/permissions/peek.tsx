import { post } from "@lantharos/adler";

import { t } from "../../../../../app/i18n/index.ts";
import { Dialog } from "../dialog.tsx";
import type { PeekPrompt } from "../feeds.ts";

const COPY = {
  see: { title: "peek-see-request", description: "peek-see-description", icon: "focus-windows" },
  use: { title: "peek-use-request", description: "peek-use-description", icon: "input-mouse" },
} as const;

export function Peek(props: { prompt: PeekPrompt }) {
  const copy = COPY[props.prompt.level];
  const answer = (choice: "deny" | "once" | "until-quit") => post("answer", { answer: choice });
  return (
    <Dialog
      icon={copy.icon}
      title={t(copy.title)}
      description={t(copy.description)}
      size="roomy"
      choices={[
        { label: t("peek-deny"), pick: () => answer("deny") },
        { label: t("peek-allow-once"), pick: () => answer("once") },
        { label: t("peek-allow-until-quit"), pick: () => answer("until-quit"), suggested: true },
      ]}
    />
  );
}
