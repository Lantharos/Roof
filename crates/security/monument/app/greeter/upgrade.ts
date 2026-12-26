import { createEffect, createSignal, idle, post, untrack, type Accessor } from "@lantharos/adler";

import type { Conversation } from "../../../../../app/sign-in/conversation.ts";
import { t } from "../../../../../app/i18n/index.ts";
import { powerRefused } from "../feeds.ts";
import { blackout } from "../shade.tsx";
import { greeter } from "./feeds.ts";
import type { Action, Step } from "./steps.tsx";

const SPACE = "luft-migration:space:";
const WAITING = "luft-migration:waiting:";
const SETTINGS = "luft-migration:settings:";
const LISTED = 4;
const PROGRESS = "luft-migration:progress:";
const RESTART = "luft-migration:restart";
const UNATTENDED_MS = 120_000;

/** What people who still need a key are called, from the names of their accounts. */
function called(users: string) {
  const people = greeter()?.people ?? [];
  return users
    .split(",")
    .map((user) => people.find((person) => person.user === user)?.name || user)
    .join(", ");
}

/** The first few files, and how many there are besides. */
function listed(paths: string) {
  const files = paths.split(",");
  const names = files.slice(0, LISTED).join(", ");
  return files.length > LISTED ? t("migration-settings-more", { names, count: files.length - LISTED }) : names;
}

/** The steps to the upgrade, which someone puts off only where it can't go on. */
export function upgrade(talk: Conversation, asked: Accessor<string | null>): () => Step | null {
  const [unattended, setUnattended] = createSignal(false);
  const [refused, setRefused] = createSignal(false);
  const [postponed, setPostponed] = createSignal(false);
  const [downloaded, setDownloaded] = createSignal<number | null>(null);
  const on: Action = { label: "step-continue", run: () => talk.submit("continue") };
  const retry: Action = { label: "migration-retry", run: () => talk.submit("retry") };
  const renew: Action = { label: "migration-new-key", run: () => talk.submit("new-key") };
  const later: Action = {
    label: "migration-later",
    run() {
      setPostponed(true);
      talk.submit("later");
    },
  };
  const restart: Action = {
    label: "greeter-restart",
    run() {
      setRefused(false);
      blackout(() => post("power", "restart"));
    },
  };
  talk.heard((said) => {
    if (said.kind !== "message") return setDownloaded(null);
    if (said.text.startsWith(PROGRESS)) setDownloaded(Number(said.text.slice(PROGRESS.length)));
  });
  idle(UNATTENDED_MS, { idled: () => setUnattended(asked() !== null) });
  createEffect(() => {
    const question = asked();
    untrack(() => {
      if (question === null) {
        setUnattended(false);
        setPostponed(false);
      }
      if (question === RESTART) restart.run();
    });
  });
  createEffect(() => powerRefused() && untrack(() => setRefused(asked() === RESTART)));

  return () => {
    const question = asked();
    if (question === null || postponed()) return null;
    const postpone = unattended() ? undefined : later;
    const percent = downloaded();
    const busy = percent === null || percent === 100 ? "migration-preparing" : "migration-downloading";
    const done = percent ?? 0;
    if (question.startsWith(SPACE)) {
      return { title: "migration-space-title", detail: "migration-space-detail", amount: Number(question.slice(SPACE.length)), main: postpone };
    }
    if (question.startsWith(WAITING)) {
      return { title: "migration-waiting-title", detail: "migration-waiting-detail", names: called(question.slice(WAITING.length)), main: postpone, other: renew };
    }
    if (question.startsWith(SETTINGS)) {
      return { title: "migration-settings-title", detail: "migration-settings-detail", names: listed(question.slice(SETTINGS.length)), main: on };
    }
    switch (question) {
      case "luft-migration:admin":
        return { title: "migration-admin-title", detail: "migration-admin-detail", main: postpone, other: renew };
      case "luft-migration:encrypt":
        return { title: "migration-encrypt-title", detail: "migration-encrypt-detail", main: on, busy, done };
      case "Your personal recovery key: ":
        return { title: "recovery-enter-title", detail: "migration-personal-key-detail", other: renew };
      case "luft-migration:prepare":
        return { title: "migration-protect-title", detail: "migration-protect-detail", main: on };
      case "Disk recovery key: ":
        return { title: "migration-key-title", detail: "migration-key-detail", other: postpone, busy, done };
      case "Check personal recovery key: ":
        return { title: "recovery-wrong-title", detail: "recovery-wrong-detail", other: renew };
      case "Check the disk recovery key: ":
        return { title: "recovery-wrong-title", detail: "recovery-wrong-detail", other: postpone, busy, done };
      case "luft-migration:power":
        return { title: "migration-power-title", detail: "migration-power-detail", main: retry, other: postpone, busy, done };
      case "luft-migration:offline":
        return { title: "migration-offline-title", detail: "migration-offline-detail", main: retry, other: postpone, busy, done };
      case "luft-migration:update":
        return { title: "migration-update-title", detail: "migration-update-detail", main: restart, other: postpone };
      case "luft-migration:older-key":
        return { title: "migration-older-key-title", detail: "migration-older-key-detail", main: postpone };
      case "luft-migration:unsupported":
        return { title: "migration-unsupported-title", detail: "migration-unsupported-detail", main: postpone };
      case "luft-migration:failed":
        return { title: "migration-failed-title", detail: "migration-failed-detail", main: retry, other: postpone, busy, done };
      case RESTART:
        return refused()
          ? { title: "migration-finish-title", detail: "migration-restart-detail", main: restart }
          : { title: "migration-restart-title", detail: "migration-restart-detail", busy: "migration-restarting", waiting: true };
      default:
        return null;
    }
  };
}
