use libpulse_binding::context::introspect::CardPortInfo;
use libpulse_binding::def::{DevicePortType, PortAvailable};
use libpulse_binding::direction;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Choice {
    Headphones,
    Headset,
    Microphone,
}

impl Choice {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Headphones => "headphones",
            Self::Headset => "headset",
            Self::Microphone => "microphone",
        }
    }

    pub(super) fn named(name: &str) -> Option<Self> {
        [Self::Headphones, Self::Headset, Self::Microphone]
            .into_iter()
            .find(|choice| choice.name() == name)
    }
}

pub(super) struct Port {
    pub(super) name: String,
    pub(super) kind: DevicePortType,
    pub(super) group: Option<String>,
    pub(super) input: bool,
    pub(super) priority: u32,
    pub(super) unplugged: bool,
}

impl Port {
    pub(super) fn of(port: &CardPortInfo) -> Self {
        Self {
            name: port.name.as_deref().unwrap_or_default().to_owned(),
            kind: port.r#type,
            group: port.availability_group.as_deref().map(str::to_owned),
            input: port.direction.contains(direction::FlagSet::INPUT),
            priority: port.priority,
            unplugged: port.available == PortAvailable::No,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Jack {
    pub(super) headphones: String,
    pub(super) headset_mic: Option<String>,
    pub(super) headphone_mic: Option<String>,
    pub(super) internal_mic: Option<String>,
    pub(super) speaker: Option<String>,
    pub(super) plugged: bool,
}

impl Jack {
    pub(super) fn of(ports: &[Port]) -> Option<Self> {
        let best = |wanted: &dyn Fn(&Port) -> bool| {
            ports
                .iter()
                .filter(|port| wanted(port))
                .max_by_key(|port| port.priority)
        };
        let headphones =
            best(&|port| port.kind == DevicePortType::Headphones && port.group.is_some())?;
        let in_jack =
            |port: &Port, kind| port.input && port.group == headphones.group && port.kind == kind;
        let name = |port: Option<&Port>| port.map(|port| port.name.clone());
        let jack = Self {
            headphones: headphones.name.clone(),
            headset_mic: name(best(&|port| in_jack(port, DevicePortType::Headset))),
            headphone_mic: name(best(&|port| in_jack(port, DevicePortType::Mic))),
            internal_mic: name(best(&|port| {
                port.kind == DevicePortType::Mic && port.group.is_none()
            })),
            speaker: name(best(&|port| port.kind == DevicePortType::Speaker)),
            plugged: !headphones.unplugged,
        };
        (jack.headset_mic.is_some() || jack.headphone_mic.is_some()).then_some(jack)
    }

    pub(super) fn choices(&self) -> Vec<Choice> {
        let mut choices = vec![Choice::Headphones];
        if self.headset_mic.is_some() {
            choices.push(Choice::Headset);
        }
        if self.headphone_mic.is_some() {
            choices.push(Choice::Microphone);
        }
        choices
    }

    pub(super) fn ports_for(&self, choice: Choice) -> [Option<&str>; 2] {
        let (output, input) = match choice {
            Choice::Headphones => (Some(&self.headphones), &self.internal_mic),
            Choice::Headset => (Some(&self.headphones), &self.headset_mic),
            Choice::Microphone => (self.speaker.as_ref(), &self.headphone_mic),
        };
        [output.map(String::as_str), input.as_deref()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn port(name: &str, kind: DevicePortType, group: Option<&str>, input: bool) -> Port {
        Port {
            name: name.to_owned(),
            kind,
            group: group.map(str::to_owned),
            input,
            priority: 100,
            unplugged: false,
        }
    }

    fn combo_jack() -> Vec<Port> {
        vec![
            port(
                "analog-output-speaker",
                DevicePortType::Speaker,
                None,
                false,
            ),
            port(
                "analog-output-headphones",
                DevicePortType::Headphones,
                Some("Legacy 1"),
                false,
            ),
            port("analog-input-internal-mic", DevicePortType::Mic, None, true),
            port(
                "analog-input-headset-mic",
                DevicePortType::Headset,
                Some("Legacy 1"),
                true,
            ),
            port(
                "analog-input-headphone-mic",
                DevicePortType::Mic,
                Some("Legacy 1"),
                true,
            ),
        ]
    }

    #[test]
    fn a_combo_jack_offers_every_use() {
        let jack = Jack::of(&combo_jack()).expect("a combo jack is a headset jack");
        assert_eq!(
            jack.choices(),
            [Choice::Headphones, Choice::Headset, Choice::Microphone]
        );
        assert_eq!(
            jack.ports_for(Choice::Microphone),
            [
                Some("analog-output-speaker"),
                Some("analog-input-headphone-mic")
            ]
        );
        assert_eq!(
            jack.ports_for(Choice::Headphones),
            [
                Some("analog-output-headphones"),
                Some("analog-input-internal-mic")
            ]
        );
    }

    #[test]
    fn a_mic_in_another_jack_is_not_the_headsets() {
        let mut ports = combo_jack();
        ports.retain(|port| port.kind != DevicePortType::Headset);
        ports
            .iter_mut()
            .filter(|port| port.kind == DevicePortType::Mic && port.group.is_some())
            .for_each(|mic| mic.group = Some("Legacy 2".into()));
        assert_eq!(Jack::of(&ports), None);
    }
}
