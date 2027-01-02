import { after, createEffect, createSignal, onKey, untrack } from "@lantharos/adler";
import { post } from "@lantharos/adler/shell";

import { t } from "../../../../../app/i18n/index.ts";
import { palette } from "../../../../../app/look/palette.ts";
import { confirming } from "../../../../../app/sign-in/confirming.ts";
import { conversation } from "../../../../../app/sign-in/conversation.ts";
import { matchShown } from "../../../../../app/sign-in/fingerprint-glyph.tsx";
import { fingerprint, reading } from "../../../../../app/sign-in/fingerprint.ts";
import { Method } from "../../../../../app/sign-in/method.tsx";
import { shaker } from "../../../../../app/sign-in/shake.ts";
import { knownWays } from "../../../../../app/sign-in/ways.ts";
import type { Way } from "../../../../../app/sign-in/words.ts";
import { Dialog } from "../dialog.tsx";
import type { PolkitPrompt } from "../feeds.ts";
import { askingApp } from "./asking.ts";
import { People } from "./people.tsx";

const DEFAULT_ICON = "security-high";
const printable = (text: string | null) => !!text && /^\P{C}+$/u.test(text) && text.trim() !== "";

/**
 * Asks an administrator to allow a change, in the ways they sign in, opening
 * on the best one they have.
 */
export function Polkit(props: { prompt: PolkitPrompt }) {
  const { prompt } = props;
  const asking = askingApp(prompt.launchers);
  const [uid, setUid] = createSignal(prompt.chosen);
  const [asked, setAsked] = createSignal(true);
  const [text, setText] = createSignal("");
  const [revealed, setRevealed] = createSignal(false);
  const { offset, shake } = shaker();
  let finished = false;
  let readingFor = prompt.chosen;

  const administrator = () => prompt.people.find((person) => person.uid === uid()) ?? prompt.people[0];
  const ways = () => knownWays(administrator().ways);

  const finish = (confirmed: boolean) => {
    if (finished) return;
    finished = true;
    post("answer", { confirmed });
  };
  const talk = conversation("confirm", () => finish(true), () => ({ user: administrator().user, way: sign.running() ?? "password" }));
  const sign = confirming(talk, ways);
  talk.failures(shake);

  const use = (way: Way) => {
    if (way !== "fingerprint") setText("");
    sign.use(way);
  };
  const begin = () => {
    sign.stop();
    setText("");
    setAsked(!administrator().passwordless);
    if (asked()) sign.begin();
  };

  createEffect(() => {
    const person = administrator();
    untrack(() => {
      if (person.uid !== readingFor) {
        readingFor = person.uid;
        post("fingerprint", { user: person.user, uid: person.uid });
      }
      begin();
    });
  });
  createEffect(() => {
    sign.usable();
    untrack(() => !text() && sign.reconsider());
  });
  fingerprint(() => after(matchShown, () => finish(true)), shake);

  const submit = () => {
    talk.submit(text());
    setText("");
    setRevealed(false);
  };
  const allow = () => {
    if (asked()) return submit();
    setAsked(true);
    sign.begin();
  };
  const type = (typed: string) => {
    if (talk.busy()) return;
    if (sign.way() === "fingerprint") {
      if (!ways().includes("password")) return;
      use("password");
    }
    setText(text() + typed);
    talk.quiet();
  };

  onKey((key) => {
    if (!asked() || talk.waiting()) return;
    if (key.key === "BackSpace") return setText(key.ctrl ? "" : [...text()].slice(0, -1).join(""));
    if (key.ctrl && key.key === "u") return setText("");
    if (printable(key.text) && !key.ctrl && !key.alt && !key.logo) type(key.text!);
  });

  const title = asking ? t("polkit-allow-app-title", { app: asking.name }) : t("polkit-allow-title");
  return (
    <Dialog
      icon={(prompt.icon || DEFAULT_ICON).replace(/-symbolic$/, "")}
      picture={asking?.icon ? <image class="size-11 mb-2" src={asking.icon} fit="contain" /> : undefined}
      title={title}
      description={prompt.message}
      size="roomy"
      choices={() => [
        { label: t("polkit-cancel"), pick: () => finish(false) },
        { label: t("polkit-allow"), pick: allow, enabled: () => !asked() || text() !== "", suggested: asked() },
      ]}
    >
      <view class="flex-col gap-4">
        {prompt.choosing && <People people={prompt.people} chosen={uid} choose={setUid} />}
        {() =>
          asked() && (
            <Method
              conversation={talk}
              ways={sign.usable}
              way={sign.way}
              reading={reading}
              text={text}
              revealed={revealed}
              offset={offset}
              warning={palette.warning}
              waitingIcon={32}
              use={use}
              reveal={() => setRevealed(!revealed())}
              submit={submit}
            />
          )
        }
      </view>
    </Dialog>
  );
}
