import { createMemo, createSignal } from "@lantharos/adler";
import { app, launch, post, type AppInfo } from "@lantharos/adler/shell";

import { t } from "../../../../../app/i18n/index.ts";
import { Dialog, type Choice } from "../dialog.tsx";
import { choices, type AppsPrompt } from "../feeds.ts";
import { Glyph, List, Row } from "./rows.tsx";

const STORE = "com.lantharos.schelf";

function heading(prompt: AppsPrompt): { title: string; description: string } {
  const kind = prompt.type;
  if (prompt.name) {
    return {
      title: t("portal-app-chooser-open-title", { name: prompt.name }),
      description: kind ? t("portal-app-chooser-open-kind", { kind }) : t("portal-app-chooser-open-description"),
    };
  }
  return {
    title: t("portal-app-chooser-title"),
    description: kind ? t("portal-app-chooser-kind", { kind }) : t("portal-app-chooser-description"),
  };
}

function installed(ids: string[], lastChoice: string): AppInfo[] {
  return ids
    .map((id) => app(id))
    .filter((info) => info.file)
    .sort((a, b) => Number(b.id === lastChoice) - Number(a.id === lastChoice) || a.name.localeCompare(b.name));
}

function AppIcon(props: { info: AppInfo }) {
  return props.info.icon ? <image class="size-7 shrink-0" src={props.info.icon} fit="contain" /> : <Glyph name="application-x-executable" />;
}

export function Apps(props: { prompt: AppsPrompt }) {
  const { prompt } = props;
  const listed = createMemo(() => installed(choices() ?? prompt.choices, prompt.lastChoice));
  const [picked, setPicked] = createSignal("");
  const chosen = () => [picked(), prompt.lastChoice].find((id) => listed().some((info) => info.id === id)) ?? listed()[0]?.id ?? "";
  const open = () => post("answer", { choice: chosen() });
  const pick = (id: string) => (id === chosen() ? open() : setPicked(id));
  const store = app(STORE);
  const findInStore = () => {
    launch(STORE, [`schelf:search?${encodeURIComponent(prompt.type)}`]);
    post("answer", {});
  };
  const offered: Choice[] = [
    { label: t("portal-cancel"), pick: () => post("answer", {}) },
    ...(store.file ? [{ label: t("portal-app-chooser-find"), pick: findInStore }] : []),
    { label: t("portal-app-chooser-open"), enabled: () => chosen() !== "", pick: open, suggested: true },
  ];
  return (
    <Dialog icon="application-x-executable" {...heading(prompt)} choices={offered}>
      {() =>
        listed().length ? (
          <List>
            {listed().map((info) => (
              <Row picture={<AppIcon info={info} />} title={info.name} chosen={() => chosen() === info.id} checks onClick={() => pick(info.id)} />
            ))}
          </List>
        ) : (
          <Row title={t("portal-app-chooser-nothing-installed")} />
        )
      }
    </Dialog>
  );
}
