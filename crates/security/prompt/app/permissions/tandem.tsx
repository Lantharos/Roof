import { post } from "@lantharos/adler";

import { t } from "../../../../../app/i18n/index.ts";
import { Dialog } from "../dialog.tsx";
import type { TandemPrompt } from "../feeds.ts";

const COPY = {
  private: { title: "tandem-private-request", description: "tandem-private-description", icon: "focus-windows" },
  see: { title: "tandem-see-request", description: "tandem-see-description", icon: "focus-windows" },
  use: { title: "tandem-use-request", description: "tandem-use-description", icon: "input-mouse" },
} as const;

export function Tandem(props: { prompt: TandemPrompt }) {
  const copy = COPY[props.prompt.level];
  const answer = (choice: "deny" | "always" | "until-quit") => post("answer", { answer: choice });
  return (
    <Dialog
      icon={copy.icon}
      title={props.prompt.app ? t("tandem-request", { app: props.prompt.app.split("/").at(-1)! }) : t(copy.title)}
      description={[t(copy.description), props.prompt.app].filter(Boolean).join("\n")}
      size="report"
      preferred={1}
      choices={[
        { label: t("tandem-deny"), pick: () => answer("deny") },
        { label: t("tandem-until-quit"), pick: () => answer("until-quit"), suggested: true },
        ...(props.prompt.app ? [{ label: t("tandem-always"), pick: () => answer("always") }] : []),
      ]}
    />
  );
}
