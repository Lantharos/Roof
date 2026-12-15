import { app, createMemo, createSignal, launch, post, type AppInfo } from "@lantharos/adler";

import { Dialog, type Choice } from "../dialog.tsx";
import { choices, type AppsPrompt } from "../feeds.ts";
import { Glyph, List, Row } from "./rows.tsx";

const STORE = "com.lantharos.schelf";

function heading(prompt: AppsPrompt): { title: string; description: string } {
  const kind = prompt.type;
  if (prompt.name) {
    return {
      title: `Open “${prompt.name}”`,
      description: kind ? `Choose an app to open it (${kind}).` : "Choose an app to open it.",
    };
  }
  return {
    title: "Choose an app",
    description: kind ? `Choose an app for this kind of file (${kind}).` : "Choose an app to continue.",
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
    { label: "Cancel", pick: () => post("answer", {}) },
    ...(store.file ? [{ label: "Find an app", pick: findInStore }] : []),
    { label: "Open", enabled: () => chosen() !== "", pick: open },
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
          <Row title="No installed app can open this" />
        )
      }
    </Dialog>
  );
}
