import { after, createEffect, createSignal, onKey, post, untrack } from "@lantharos/adler";

import { t } from "../../../../../app/i18n/index.ts";
import { palette } from "../../../../../app/palette.ts";
import { conversation } from "../../../../../app/sign-in/conversation.ts";
import { matchShown } from "../../../../../app/sign-in/fingerprint-glyph.tsx";
import { reading } from "../../../../../app/sign-in/fingerprint.ts";
import { Method } from "../../../../../app/sign-in/method.tsx";
import { shaker } from "../../../../../app/sign-in/shake.ts";
import { knownWays, pickWay, usableWays } from "../../../../../app/sign-in/ways.ts";
import { fieldHint, type Way } from "../../../../../app/sign-in/words.ts";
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
  const [way, setWay] = createSignal<Way>("password");
  const [confirming, setConfirming] = createSignal(false);
  const [text, setText] = createSignal("");
  const [revealed, setRevealed] = createSignal(false);
  const { offset, shake } = shaker();
  let running: Way | null = null;
  let finished = false;
  let readingFor = prompt.chosen;

  const administrator = () => prompt.people.find((person) => person.uid === uid()) ?? prompt.people[0];
  const ways = () => knownWays(administrator().ways);
  const lidClosed = () => reading()?.lidClosed ?? false;
  const usable = () => usableWays(ways(), lidClosed());

  const finish = (confirmed: boolean) => {
    if (finished) return;
    finished = true;
    post("answer", { confirmed });
  };
  const talk = conversation("confirm", () => finish(true), () => ({ user: administrator().user, way: running ?? "password" }));
  talk.failures(shake);

  const converse = () => {
    const chosen = way();
    const next = chosen === "fingerprint" ? (ways().includes("password") ? "password" : null) : chosen;
    if (next === running) return;
    running = next;
    if (!next) return talk.stop();
    talk.restart();
    talk.showHint(fieldHint(next));
  };
  const use = (chosen: Way) => {
    setWay(chosen);
    if (chosen !== "fingerprint") setText("");
    converse();
  };
  const begin = () => {
    running = null;
    talk.stop();
    setText("");
    if (administrator().passwordless) return setConfirming(true);
    setConfirming(false);
    use(pickWay(ways(), lidClosed()));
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
    lidClosed();
    untrack(() => !text() && !confirming() && use(pickWay(ways(), lidClosed())));
  });
  createEffect(() => {
    if (reading()?.confirmed) untrack(() => after(matchShown, () => finish(true)));
  });

  const submit = () => {
    talk.submit(text());
    setText("");
    setRevealed(false);
  };
  const allow = () => {
    if (!confirming()) return submit();
    setConfirming(false);
    running = "password";
    talk.restart();
  };
  const type = (typed: string) => {
    if (talk.busy()) return;
    if (way() === "fingerprint") {
      if (!ways().includes("password")) return;
      use("password");
    }
    setText(text() + typed);
    talk.quiet();
  };

  onKey((key) => {
    if (confirming() || talk.waiting()) return;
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
      choices={[
        { label: t("polkit-cancel"), pick: () => finish(false) },
        { label: t("polkit-allow"), pick: allow, enabled: () => confirming() || text() !== "", suggested: true },
      ]}
    >
      <view class="flex-col gap-4">
        {prompt.choosing && <People people={prompt.people} chosen={uid} choose={setUid} />}
        {() =>
          !confirming() && (
            <Method
              conversation={talk}
              ways={usable}
              way={way}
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
