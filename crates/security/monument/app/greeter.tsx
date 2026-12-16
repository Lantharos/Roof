import { createEffect, createSignal, onKey, onScroll, post, quit, render, screen, untrack } from "@lantharos/adler";

import { t } from "../../../../app/i18n/index.ts";
import { followScheme } from "../../../../app/scheme.ts";
import { conversation } from "../../../../app/sign-in/conversation.ts";
import { Backdrop, Covers } from "./backdrop.tsx";
import { Clock } from "./clocks/clock.tsx";
import { layoutFor } from "./clocks/layout.ts";
import { Controls } from "./controls/controls.tsx";
import { desktop } from "./feeds.ts";
import { powerEntries, preferredSession, sessionControl } from "./greeter/choices.tsx";
import { fingerprintState, greeter, remembered, signIn, wake, type Person, type Session } from "./greeter/feeds.ts";
import { People } from "./greeter/people.tsx";
import { Prompt, type Talk } from "./prompt.tsx";
import { blackout, Shade, shade } from "./shade.tsx";

const PEOPLE_BOTTOM = 24 + 40 + 28;

followScheme(desktop);

const [awake, setAwake] = createSignal(false);
const [chosen, setChosen] = createSignal<Person | null | undefined>(undefined);
const [typed, setTyped] = createSignal<string | null>(null);
const [session, setSession] = createSignal<Session | null>(null);
const [method, setMethod] = createSignal<"password" | "fingerprint" | null>(null);
const [powerAsked, setPowerAsked] = createSignal(0);
const layout = () => layoutFor(screen().height);

const user = () => chosen()?.user ?? typed();
const asksName = () => chosen() === null && typed() === null;
const signedIn = (way: "password" | "fingerprint") => {
  const name = user();
  if (method() || !name) return;
  setMethod(way);
  post("greeter", { do: "remember", user: name, session: session()?.id ?? "", method: way });
};
const talk = conversation("sign-in", () => signedIn("password"), () => ({ user: user() ?? undefined }));

const prompt: Talk = {
  busy: () => !asksName() && talk.busy(),
  hint: () => (asksName() ? t("greeter-user-name") : talk.hint()),
  secret: () => !asksName() && talk.secret(),
  told: () => (asksName() ? null : talk.told()),
  quiet: () => talk.quiet(),
  failures: (failed) => talk.failures(failed),
  submit(text) {
    if (!asksName()) return talk.submit(text);
    const name = text.trim();
    if (!name) return;
    setTyped(name);
    talk.restart();
  },
};

const choose = (person: Person | null) => {
  if (method() || person === chosen()) return;
  setChosen(person);
  setTyped(null);
  setSession(preferredSession(greeter()!, person));
  post("greeter", { do: "show", uid: person?.uid });
  if (person) post("fingerprint", { user: person.user, uid: person.uid });
  if (!awake()) return;
  if (person) talk.restart();
  else talk.stop();
};

const wakeUp = () => {
  setAwake(true);
  if (!asksName()) talk.start();
};
const sleep = () => {
  if (typed() !== null && chosen() === null) {
    setTyped(null);
    talk.stop();
    return;
  }
  setAwake(false);
  talk.stop();
};

createEffect(() => {
  const shown = greeter();
  if (!shown) return;
  untrack(() => {
    const current = chosen();
    const still = current && shown.people.find((person) => person.user === current.user);
    if (current === undefined || (current && !still)) choose(shown.people.find((person) => person.user === shown.chosen) ?? shown.people[0] ?? null);
  });
});
createEffect(() => wake() && untrack(() => post("greeter", { do: "show", uid: chosen()?.uid })));

createEffect(() => {
  const name = remembered();
  const way = untrack(method);
  const start = untrack(session);
  if (!name || !way || !start) return;
  const language = untrack(greeter)?.language || untrack(chosen)?.language;
  const environment = [...start.environment, ...(language ? [`LANG=${language}`] : [])];
  post(way === "fingerprint" ? "fingerprint" : "sign-in", { do: "start", command: start.command, environment });
});
createEffect(() => {
  if (signIn()?.kind === "started" || fingerprintState()?.started) untrack(() => blackout(quit));
});
createEffect(() => {
  if (signIn()?.kind === "failed") untrack(() => setMethod(null));
});

shade(sleep);
onScroll((delta) => (delta > 0 ? wakeUp() : sleep()));
onKey((key) => {
  if (key.key === "XF86PowerOff") setPowerAsked(powerAsked() + 1);
});

const shownPerson = () => {
  const person = chosen();
  return person ?? (person === null ? { name: typed() ?? "", icon: null } : undefined);
};

render(() => (
  <view class="w-full h-full relative" onClick={wakeUp}>
    <Backdrop />
    <Covers />
    <view class="absolute inset-0 starting:opacity-0 starting:scale-[1.03] delay-[196ms] ease-smooth">
      <Clock layout={layout} awake={awake} />
      <Prompt
        person={shownPerson}
        conversation={prompt}
        awake={awake}
        bottom={() => layout().margin}
        wake={wakeUp}
        sleep={sleep}
        confirmed={() => signedIn("fingerprint")}
      />
      <People
        people={() => greeter()?.people ?? []}
        others={() => greeter()?.others ?? true}
        chosen={chosen}
        choose={choose}
        bottom={PEOPLE_BOTTOM}
      />
      <Controls before={[sessionControl(greeter, session, setSession)]} power={powerEntries} powerAsked={powerAsked} />
    </view>
    <Shade />
  </view>
));
