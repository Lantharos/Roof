import { createSignal, post } from "@lantharos/adler";

import { t } from "../../../../../app/i18n/index.ts";
import { Dialog } from "../dialog.tsx";
import type { Device, UsbPrompt } from "../feeds.ts";
import { Glyph, List, named, Row } from "./rows.tsx";

function described(device: Device): { title: string; subtitle: string } {
  const maker = device.vendor || t("usb-unknown-maker");
  return {
    title: device.model || t("usb-unknown-device"),
    subtitle: device.serial ? `${maker} · ${device.serial}` : maker,
  };
}

export function Usb(props: { prompt: UsbPrompt }) {
  const { prompt } = props;
  const [chosen, setChosen] = createSignal(prompt.devices.map((device) => device.id));
  const isChosen = (device: Device) => chosen().includes(device.id);
  const toggle = (device: Device) =>
    setChosen(isChosen(device) ? chosen().filter((id) => id !== device.id) : [...chosen(), device.id]);
  const name = named(prompt.appId);
  const one = prompt.devices.length === 1;
  return (
    <Dialog
      icon="media-removable"
      title={t("usb-title", { count: prompt.devices.length, appName: name.object })}
      description={t("usb-description", { count: prompt.devices.length, appName: name.subject })}
      choices={[
        { label: t("portal-deny"), pick: () => post("answer", { devices: [] }) },
        { label: t("portal-allow"), enabled: () => chosen().length > 0, pick: () => post("answer", { devices: chosen() }) },
      ]}
    >
      <List>
        {prompt.devices.map((device) => (
          <Row
            picture={<Glyph name="media-removable" />}
            {...described(device)}
            chosen={() => isChosen(device)}
            checks
            onClick={() => toggle(device)}
          />
        ))}
      </List>
    </Dialog>
  );
}
