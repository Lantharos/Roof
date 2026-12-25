use std::os::fd::BorrowedFd;
use std::sync::mpsc::Sender;

use adler::{Feed, Update};
use feeds::outbox::{Inbox, Outbox};
use serde_json::Value;

use crate::feeds::Players;
use crate::osd::brightness::{self, Brightness, Light, Shown, Step};
use crate::osd::desktop::{accessibility, devices, launch::Launcher};
use crate::osd::idle;
use crate::osd::keys::Shared;
use crate::osd::notice::{Notice, Osd};
use crate::osd::sound::{Change, Chime, Origin, Sound, Volume};
use crate::osd::system::{self, Ending, Job, Radio};
use crate::overlays::Fader;

const LOCK_KEYS: [(&str, &str, [&str; 2]); 2] = [
    (
        "capsLock",
        "caps-lock",
        ["media-keys-caps-lock-off", "media-keys-caps-lock-on"],
    ),
    (
        "numLock",
        "num-lock",
        ["media-keys-num-lock-off", "media-keys-num-lock-on"],
    ),
];

pub(crate) struct Actions {
    osd: Osd,
    inbox: Inbox,
    keys: Shared,
    launcher: Launcher,
    sound: Sender<Sound>,
    system: async_channel::Sender<Job>,
    brightness: Sender<Brightness>,
    locks: Option<Value>,
}

impl Actions {
    pub(crate) fn start(
        osd: Osd,
        outbox: Outbox,
        inbox: Inbox,
        keys: Shared,
        fader: Fader,
        sound: Sender<Sound>,
        players: Players,
    ) -> Result<Self, adler::Error> {
        let launcher = Launcher::new(outbox.clone());
        let system = system::start(osd.clone(), launcher.clone(), sound.clone(), players)?;
        let brightness = brightness::start(osd.clone(), outbox)?;
        let (dimming, dimming_screens) = (system.clone(), brightness.clone());
        idle::follow(move |dimmed| {
            fader.idle(dimmed);
            let _ = dimming.try_send(Job::Dimmed(dimmed));
            let _ = dimming_screens.send(Brightness::Dimmed(dimmed));
        });
        Ok(Self {
            sound,
            system,
            brightness,
            osd,
            inbox,
            keys,
            launcher,
            locks: None,
        })
    }

    fn press(&mut self, name: &str, output: Option<String>) {
        let volume = |output, change, quiet, precise| Volume {
            output,
            change,
            quiet,
            precise,
        };
        let job = match name {
            "volume-mute" => return self.volume(volume(true, Change::Mute, false, false)),
            "volume-down" => return self.volume(volume(true, Change::Down, false, false)),
            "volume-up" => return self.volume(volume(true, Change::Up, false, false)),
            "volume-mute-quiet" => return self.volume(volume(true, Change::Mute, true, false)),
            "volume-down-quiet" => return self.volume(volume(true, Change::Down, true, false)),
            "volume-up-quiet" => return self.volume(volume(true, Change::Up, true, false)),
            "volume-down-precise" => return self.volume(volume(true, Change::Down, false, true)),
            "volume-up-precise" => return self.volume(volume(true, Change::Up, false, true)),
            "mic-mute" => return self.volume(volume(false, Change::Mute, false, false)),
            "screen-brightness-up" => return self.brightness(Step::Up, None),
            "screen-brightness-down" => return self.brightness(Step::Down, None),
            "screen-brightness-cycle" => return self.brightness(Step::Cycle, None),
            "screen-brightness-up-monitor" => return self.brightness(Step::Up, output),
            "screen-brightness-down-monitor" => return self.brightness(Step::Down, output),
            "screen-brightness-cycle-monitor" => return self.brightness(Step::Cycle, output),
            "touchpad-toggle" => return devices::touchpad(&self.osd, None),
            "touchpad-on" => return devices::touchpad(&self.osd, Some(true)),
            "touchpad-off" => return devices::touchpad(&self.osd, Some(false)),
            "magnifier" => return accessibility::toggle(accessibility::MAGNIFIER),
            "screenreader" => return accessibility::toggle(accessibility::SCREEN_READER),
            "on-screen-keyboard" => return accessibility::toggle(accessibility::SCREEN_KEYBOARD),
            "increase-text-size" => return accessibility::text_size(true),
            "decrease-text-size" => return accessibility::text_size(false),
            "toggle-contrast" => return accessibility::toggle(accessibility::HIGH_CONTRAST),
            "magnifier-zoom-in" => return accessibility::zoom(true),
            "magnifier-zoom-out" => return accessibility::zoom(false),
            "logout" => Job::End(Ending::Logout),
            "reboot" => Job::End(Ending::Restart),
            "shutdown" => Job::End(Ending::PowerOff),
            "control-center" => {
                return self.launcher.command(&["gio", "open", "luft-settings:"]);
            }
            "play" | "pause" | "stop" | "previous" | "next" | "playback-rewind"
            | "playback-forward" | "playback-repeat" | "playback-random" => {
                Job::Player(name.trim_start_matches("playback-").to_owned())
            }
            "keyboard-brightness-up" => Job::Keyboard(system::KeyboardStep::Up),
            "keyboard-brightness-down" => Job::Keyboard(system::KeyboardStep::Down),
            "keyboard-brightness-toggle" => Job::Keyboard(system::KeyboardStep::Toggle),
            "rotate-video-lock" => Job::RotationLock,
            "battery-status" => Job::Battery,
            "rfkill" => Job::Radios(Radio::All),
            "rfkill-bluetooth" => Job::Radios(Radio::Bluetooth),
            "eject" => Job::Eject,
            "www" | "email" | "calculator" | "media" | "home" | "terminal" => {
                Job::Launch(name.to_owned())
            }
            "screensaver" => Job::Lock,
            "power" => Job::PowerButton,
            "suspend" => Job::Sleep(system::Sleep::Suspend),
            "hibernate" => Job::Sleep(system::Sleep::Hibernate),
            custom => return self.custom(custom),
        };
        let _ = self.system.try_send(job);
    }

    fn volume(&self, volume: Volume) {
        let _ = self.sound.send(Sound::Volume(volume));
    }

    fn brightness(&self, step: Step, output: Option<String>) {
        let _ = self.brightness.send(Brightness::Step(step, output));
    }

    fn custom(&self, name: &str) {
        let Some(index) = name
            .strip_prefix("custom-")
            .and_then(|index| index.parse::<usize>().ok())
        else {
            return;
        };
        let command = self
            .keys
            .lock()
            .expect("never poisoned")
            .as_ref()
            .and_then(|keys| Some(keys.custom.get(index)?.command.clone()));
        if let Some(argv) = command.and_then(|command| shell_words::split(&command).ok()) {
            let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
            self.launcher.command(&argv);
        }
    }

    fn lock_keys(&mut self, locks: Value) {
        let previous = self.locks.replace(locks.clone());
        if let Some(on) = locks["numLock"].as_bool()
            && previous.as_ref().is_none_or(|locks| locks["numLock"] != on)
        {
            let _ = self.system.try_send(Job::NumLock(on));
        }
        let notices = self
            .keys
            .lock()
            .expect("never poisoned")
            .as_ref()
            .is_none_or(|keys| keys.lock_key_notices);
        let Some(previous) = previous.filter(|_| notices) else {
            return;
        };
        for (key, icon, labels) in LOCK_KEYS {
            let on = locks[key].as_bool().unwrap_or(false);
            if previous[key].as_bool().unwrap_or(false) != on {
                let state = if on { "on" } else { "off" };
                self.osd.show(Notice::labelled(
                    format!("{icon}-{state}"),
                    crate::L10N.t(labels[usize::from(on)]),
                ));
            }
        }
    }
}

impl Feed for Actions {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.inbox.fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.inbox.drain()
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        let Ok(value) = serde_json::from_str::<Value>(json) else {
            return false;
        };
        match topic {
            "key" => {
                let output = value["output"].as_str().map(str::to_owned);
                match value["name"].as_str() {
                    Some(name) => self.press(name, output),
                    None => return false,
                }
            }
            "brightness" => {
                let Some(level) = value["level"].as_f64() else {
                    return false;
                };
                self.brightness(
                    Step::Set(level),
                    value["output"].as_str().map(str::to_owned),
                );
            }
            "lockKeys" => self.lock_keys(value),
            "displays" => {
                let on = value["on"].as_bool().unwrap_or(true);
                let _ = self
                    .brightness
                    .send(Brightness::Light(Light::DisplaysOn(on)));
            }
            "chime" => {
                let chime = match (value["name"].as_str(), value["notification"].as_str()) {
                    (Some("recording-started"), _) => Chime::RecordingStarted,
                    (Some("recording-stopped"), _) => Chime::RecordingStopped,
                    (Some("screenshot"), _) => Chime::Screenshot,
                    (Some("warning"), _) => Chime::Warning,
                    (_, Some(sound)) => Chime::Notification(sound.to_owned()),
                    _ => return false,
                };
                let sender = &value["sender"];
                let sound = match sender["names"].as_array() {
                    Some(names) => Sound::UnlessOriginPlays(
                        chime,
                        Origin {
                            pids: sender["pids"]
                                .as_array()
                                .into_iter()
                                .flatten()
                                .filter_map(|pid| pid.as_u64()?.try_into().ok())
                                .collect(),
                            names: names
                                .iter()
                                .filter_map(|name| Some(name.as_str()?.to_owned()))
                                .collect(),
                        },
                    ),
                    None => Sound::Chime(chime),
                };
                let _ = self.sound.send(sound);
            }
            "outputs" => {
                let shown = value
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|output| {
                        Some(Shown {
                            name: output["name"].as_str()?.to_owned(),
                            color_mode: output["colorMode"].as_str()?.to_owned(),
                        })
                    })
                    .collect();
                let _ = self.brightness.send(Brightness::Outputs(shown));
            }
            _ => return false,
        }
        true
    }
}
