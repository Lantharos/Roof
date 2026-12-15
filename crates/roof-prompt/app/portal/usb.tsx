import { createSignal, post } from "@lantharos/adler";

import { Dialog } from "../dialog.tsx";
import type { Device, UsbPrompt } from "../feeds.ts";
import { Glyph, List, named, Row } from "./rows.tsx";

function described(device: Device): { title: string; subtitle: string } {
  const maker = device.vendor || "Unknown maker";
  return {
    title: device.model || "Unknown device",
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
      title={one ? `Let ${name.object} use this device?` : `Let ${name.object} use these devices?`}
      description={
        one
          ? `${name.subject} will be able to talk to the device directly while it’s plugged in.`
          : `${name.subject} will be able to talk to the devices directly while they’re plugged in.`
      }
      choices={[
        { label: "Don’t allow", pick: () => post("answer", { devices: [] }) },
        { label: "Allow", enabled: () => chosen().length > 0, pick: () => post("answer", { devices: chosen() }) },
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
