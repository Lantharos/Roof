import { after, createEffect, createMemo, createSignal, idle, onKey, post, quit, render, untrack, type Style } from "@lantharos/adler";

import { t } from "../../../../app/i18n/index.ts";
import { confirmStartup, startupLayout } from "../../../../app/session/startup.ts";
import { followScheme } from "../../../../app/look/scheme.ts";
import { conversation } from "../../../../app/sign-in/conversation.ts";
import { Field } from "../../../../app/sign-in/field.tsx";
import { Backdrop, clockInk, Covers } from "./backdrop.tsx";
import { alignment } from "./faces/look.ts";
import { Monument } from "./faces/monument.tsx";
import { createWake } from "./faces/wake.ts";
import { Controls } from "./controls/controls.tsx";
import { desktop } from "./feeds.ts";
import { followScreenReader, powerEntries, preferredSession, sessionControl } from "./greeter/choices.tsx";
import { dressed, greeter, remembered, typed as lookedUp, wake, type Person, type Session } from "./greeter/feeds.ts";
import { People } from "./greeter/people.tsx";
import { signing } from "./greeter/signing.ts";
import { Steps, steps } from "./greeter/steps.tsx";
import { upgrade } from "./greeter/upgrade.ts";
import { MethodEntry } from "./prompt/entry.tsx";
import { signInPanel, SignInKeyboard } from "./prompt/panel.tsx";
import { Prompt, type Entry, type Talk } from "./prompt/prompt.tsx";
import { RecoveryBox } from "./prompt/recovery.tsx";
import { light, Shade, shade } from "./shade.tsx";

const PEOPLE_BOTTOM = 24 + 40 + 28;
const LEAVE_MS = 300;
const TICK_MS = 320;
const REMEMBER_MS = 2000;
const KEY_KEPT_MS = 900_000;

followScheme(desktop);
followScreenReader();

const [chosen, setChosen] = createSignal<Person | null | undefined>(undefined);
const [typed, setTyped] = createSignal<string | null>(null);
const [typedPerson, setTypedPerson] = createSignal<Person | null>(null);
const [session, setSession] = createSignal<Session | null>(null);
const [leaving, setLeaving] = createSignal(false);
const [powerAsked, setPowerAsked] = createSignal(0);
const [held, setHeld] = createSignal<string | null>(null);
const [switched, setSwitched] = createSignal(false);
const ready = createMemo(() => !!desktop());
const look = () => desktop()!.lockLook;
const [wearsLook, setWearsLook] = createSignal(false);
createEffect(() => {
  const wallpapers = dressed()?.wallpapers;
  if (wallpapers && (!wallpapers.length || wallpapers.includes(desktop()?.wallpaper ?? ""))) setWearsLook(true);
});

confirmStartup(() => ready() && !!greeter()?.sessions.length && !leaving());

const user = () => chosen()?.user ?? typed();
const asksName = () => chosen() === null && typed() === null;
const person = () => chosen() ?? typedPerson();
/** Whether who is on this computer isn't known yet. What is typed meanwhile is for the first one chosen. */
const undecided = () => chosen() === undefined;
let early = false;
const ask = () => {
  sign.begin(early);
  early = false;
};

let gone = new Set<string>();
const leave = (step: "faded" | "remembered" | "started") => {
  gone.add(step);
  if (gone.size === 3) quit();
};
const fade = () => {
  setLeaving(true);
  after(LEAVE_MS, () => leave("faded"));
};
const finish = () => {
  const { id, command, environment } = session()!;
  const language = greeter()!.language || person()?.language;
  gone = new Set();
  after(REMEMBER_MS, () => leave("remembered"));
  if (sign.running() === "fingerprint") after(TICK_MS, () => talk.done() && fade());
  else fade();
  post("sign-in", { do: "start", command, environment: [...environment, ...(language ? [`LANG=${language}`] : [])] });
  post("greeter", { do: "remember", user: user(), session: id, method: sign.method() });
};
const talk = conversation("sign-in", finish, () => ({ user: user() ?? undefined, way: sign.running() ?? "password" }));
const { progress, awake, wake: wakeUp, sleep: rest, drag } = createWake({
  woken: () => {
    if (user()) sign.resume();
  },
  asleep: () => {
    early = false;
    setHeld(null);
    if (!talk.done()) sign.stop();
  },
});
const guide = steps(talk, upgrade);
const sign = signing(talk, person, () => awake() && !asksName() && !guide.step() && !talk.done());

const prompt: Talk = {
  busy: () => held() !== null || (!asksName() && talk.busy()),
  hint: () => (asksName() ? t("greeter-user-name") : talk.hint()),
  recovery: () => !asksName() && talk.recovery(),
  secret: () => !asksName() && talk.secret(),
  told: () => (asksName() ? null : talk.told()),
  quiet: () => talk.quiet(),
  failures: (failed) => talk.failures(failed),
  submit(text) {
    if (undecided()) return setHeld(text || null);
    if (!asksName()) {
      if (!text) return sign.resume();
      if (!sign.running()) sign.begin(true);
      return talk.submit(text);
    }
    const name = text.trim();
    if (!name) return;
    early = false;
    setTyped(name);
    post("greeter", { do: "typed", user: name });
  },
};

const choose = (picked: Person | null) => {
  if (talk.busy() || picked === chosen()) return;
  const waiting = held();
  if (!undecided()) {
    setSwitched(true);
    early = false;
  }
  setHeld(null);
  setChosen(picked);
  setTyped(null);
  setTypedPerson(null);
  setSession(preferredSession(greeter()!, picked));
  post("greeter", { do: "show", uid: picked?.uid });
  if (!awake()) return;
  if (!picked) return sign.stop();
  ask();
  if (waiting && sign.way() === "password") talk.submit(waiting);
};

const sleep = () => {
  if (talk.done()) return;
  if (guide.step()) {
    if (talk.busy()) return;
    guide.clear();
  }
  if (typed() !== null && chosen() === null) {
    setTyped(null);
    setTypedPerson(null);
    post("greeter", { do: "show" });
    sign.stop();
    return;
  }
  rest();
};

createEffect(() => {
  const shown = greeter();
  if (!shown) return;
  untrack(() => {
    const current = chosen();
    const still = current && shown.people.find((listed) => listed.user === current.user);
    if (current === undefined || (current && !still)) choose(shown.people.find((listed) => listed.user === shown.chosen) ?? shown.people[0] ?? null);
    else if (still) setChosen(still);
  });
});
createEffect(() => {
  const found = lookedUp();
  if (!found || found.user !== untrack(typed)) return;
  untrack(() => {
    setTypedPerson(found.person);
    setSession(preferredSession(greeter()!, found.person));
    if (!talk.busy()) ask();
  });
});
createEffect(() => {
  if (!wake()) return;
  light();
  untrack(() => post("greeter", { do: "show", uid: person()?.uid }));
});

createEffect(() => {
  if (remembered()) leave("remembered");
});
talk.heard(({ kind }) => {
  if (kind === "started") leave("started");
  if (kind === "failed") setLeaving(false);
});

const keyed = () => guide.written() || prompt.recovery();
shade(() => !keyed() && sleep());
idle(KEY_KEPT_MS, { idled: () => keyed() && sleep() });
const panel = signInPanel(() => awake() && !talk.done() && (guide.step() ? guide.typing() && !talk.busy() : asksName() || (sign.way() !== "fingerprint" && !talk.waiting())));
onKey((key) => {
  if (key.key === "XF86PowerOff") setPowerAsked(powerAsked() + 1);
});

const subject = () => (asksName() ? "name" : `${switched() ? user() : ""} ${sign.way()}`);
const typing = () => {
  if (!person() && !asksName()) early = true;
  return undecided() || asksName() || sign.typing();
};
const shownPerson = () => person() ?? (asksName() ? { name: "", icon: null } : { name: typed() ?? "", icon: null });

function SignInEntry(entry: Entry) {
  return () =>
    asksName() ? (
      <Field focus={entry.focus} text={entry.text} hint={prompt.hint} secret={() => false} revealed={entry.revealed} waiting={() => false} offset={entry.offset} reveal={entry.reveal} submit={entry.submit} />
    ) : (
      <MethodEntry
        entry={entry}
        conversation={{ ...talk, busy: prompt.busy }}
        custom={() => prompt.recovery() && <RecoveryBox talk={prompt} entry={entry} />}
        ways={sign.usable}
        way={sign.way}
        reading={sign.reading}
        use={sign.use}
      />
    );
}

const interfaceStyle = (): Style => ({
  position: "absolute",
  inset: [0, 0, 0, 0],
  opacity: leaving() ? 0 : 1,
  settle: "smooth",
  settleDuration: LEAVE_MS,
});

function Login() {
  return (
    <view class="w-full h-full" onClick={wakeUp} onDrag={drag} onScroll={(delta) => delta && (delta > 0 ? wakeUp() : sleep())}>
      {() =>
        ready() && (
          <Monument
            look={look}
            ink={clockInk}
            format={() => ({ twelveHour: desktop()!.twelveHour, seconds: desktop()!.showSeconds })}
            progress={progress}
            reserved={panel.reserved}
            signIn={
              <Prompt
                panel={panel}
                person={shownPerson}
                conversation={prompt}
                awake={awake}
                align={() => alignment(look().places.signIn)}
                wake={wakeUp}
                sleep={sleep}
                entry={SignInEntry}
                subject={subject}
                typing={typing}
              />
            }
          />
        )
      }
      <People
        people={() => greeter()?.people ?? []}
        others={() => greeter()?.others ?? true}
        chosen={chosen}
        choose={choose}
        bottom={PEOPLE_BOTTOM}
      />
    </view>
  );
}

render(() => (
  <view class="w-full h-full relative">
    <Backdrop ready={wearsLook} />
    <Covers />
    <view style={interfaceStyle} onLayout={startupLayout}>
      <view
        class="starting:opacity-0 starting:scale-[1.03] delay-[196ms] ease-smooth"
        style={panel.space}
      >
        {() => guide.step() ? (
          <Steps steps={guide} talk={talk} panel={panel} back={sleep} />
        ) : (
          <Login />
        )}
        <Controls before={[sessionControl(greeter, session, setSession)]} power={powerEntries} powerAsked={powerAsked} />
      </view>
      <SignInKeyboard panel={panel} />
    </view>
    <Shade />
  </view>
));
