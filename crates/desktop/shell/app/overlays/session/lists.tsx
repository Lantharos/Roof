import { symbol, type Child } from "@lantharos/adler";
import { app } from "@lantharos/adler/shell";

import { t } from "../../../../../../app/i18n/index.ts";
import { palette } from "../../../../../../app/look/palette.ts";
import type { BusyApp, Person } from "./feeds.ts";

type Picture = { kind: "app" | "avatar"; src: string } | { kind: "glyph"; name: string };

function Section(props: { title: () => string; children: Child }) {
  return (
    <view class="flex-col gap-2.5">
      <view class="text-[13px] font-semibold text-warning bg-warning-wash">{props.title}</view>
      <view class="flex-col gap-3">{props.children}</view>
    </view>
  );
}

function Icon(props: { picture: Picture }) {
  const { picture } = props;
  if (picture.kind === "glyph") return <image class="size-16" src={symbol(picture.name)} fit="contain" tint={palette.ink} />;
  if (picture.kind === "avatar") return <image class="size-16 rounded-full" src={picture.src} fit="cover" />;
  return <image class="size-16" src={picture.src} fit="contain" />;
}

function Item(props: { picture: Picture; title: string; description?: string }) {
  return (
    <view class="flex items-center gap-3">
      <Icon picture={props.picture} />
      <view class="flex-col">
        <view class="text-sm font-medium text-ink">{props.title}</view>
        {props.description && <view class="text-[13px] text-subtle">{props.description}</view>}
      </view>
    </view>
  );
}

export function BusyApps(props: { apps: BusyApp[] }) {
  return (
    <Section title={() => t("end-session-busy-apps")}>
      {props.apps.map((busy) => {
        const info = app(busy.id);
        const picture: Picture = info.icon ? { kind: "app", src: info.icon } : { kind: "glyph", name: "application-x-executable" };
        return <Item picture={picture} title={info.name} description={busy.reason} />;
      })}
    </Section>
  );
}

function personTitle(person: Person): string {
  if (person.remote) return t("end-session-remote-user", { userName: person.name });
  if (person.console) return t("end-session-console-user", { userName: person.name });
  return person.name;
}

export function People(props: { people: Person[] }) {
  return (
    <Section title={() => t("end-session-other-users")}>
      {props.people.map((person) => {
        const picture: Picture = person.icon ? { kind: "avatar", src: person.icon } : { kind: "glyph", name: "avatar-default" };
        return <Item picture={picture} title={personTitle(person)} />;
      })}
    </Section>
  );
}
