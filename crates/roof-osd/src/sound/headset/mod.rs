mod apply;
mod ports;

use std::cell::RefCell;
use std::io::Read;
use std::os::fd::OwnedFd;
use std::path::Path;
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::thread;

use libpulse_binding::callbacks::ListResult;
use libpulse_binding::context::introspect::CardInfo;
use libpulse_binding::context::subscribe::{Facility, InterestMaskSet, Operation};
use libpulse_binding::mainloop::standard::IterateResult;
use rustix::process::{Pid, PidfdFlags, Signal, pidfd_open, pidfd_send_signal};

use ports::{Choice, Jack, Port};

const PROMPT: &str = "roof-prompt";

pub(super) fn follow() {
    thread::Builder::new()
        .name("roof-osd-headset".into())
        .spawn(|| {
            if let Err(error) = run() {
                eprintln!("roof-osd: plugged-in headsets can't be followed: {error}");
            }
        })
        .expect("threads start");
}

#[derive(Default)]
struct Watch {
    card: Option<u32>,
    jack: Option<Jack>,
    showing: Option<OwnedFd>,
}

fn run() -> Result<(), adler::Error> {
    let prompt = std::env::current_exe()?.with_file_name(PROMPT);
    let (mut mainloop, context) =
        roof_status::pulse::connect("Roof headset").ok_or("the sound server isn't there")?;
    let context = Rc::new(RefCell::new(context));
    let introspect = Rc::new(context.borrow().introspect());
    let watch = Rc::new(RefCell::new(Watch::default()));
    let (tracked, listed_prompt) = (Rc::clone(&watch), prompt.clone());
    introspect.get_card_info_list(move |listed| {
        if let ListResult::Item(card) = listed {
            tracked.borrow_mut().track(card, &listed_prompt);
        }
    });
    let cards = Rc::clone(&introspect);
    context.borrow_mut().set_subscribe_callback(Some(Box::new(
        move |facility, operation, index| {
            if facility != Some(Facility::Card) {
                return;
            }
            if operation == Some(Operation::Removed) {
                watch.borrow_mut().removed(index);
                return;
            }
            let (watch, prompt) = (Rc::clone(&watch), prompt.clone());
            cards.get_card_info_by_index(index, move |listed| {
                if let ListResult::Item(card) = listed {
                    watch.borrow_mut().track(card, &prompt);
                }
            });
        },
    )));
    context
        .borrow_mut()
        .subscribe(InterestMaskSet::CARD, |_| {});
    loop {
        if !matches!(mainloop.iterate(true), IterateResult::Success(_)) {
            return Err("the sound server is gone".into());
        }
    }
}

impl Watch {
    fn track(&mut self, card: &CardInfo, prompt: &Path) {
        let ports: Vec<Port> = card.ports.iter().map(Port::of).collect();
        let Some(jack) = Jack::of(&ports) else {
            return;
        };
        let known = self.card == Some(card.index);
        let was_plugged = self.jack.as_ref().map(|jack| jack.plugged);
        self.card = Some(card.index);
        let plugged = jack.plugged;
        self.jack = Some(jack);
        if known && was_plugged != Some(plugged) {
            self.dismiss();
            if plugged {
                self.ask(prompt);
            }
        }
    }

    fn removed(&mut self, index: u32) {
        if self.card == Some(index) {
            self.card = None;
            self.jack = None;
            self.dismiss();
        }
    }

    fn dismiss(&mut self) {
        if let Some(showing) = self.showing.take() {
            let _ = pidfd_send_signal(&showing, Signal::TERM);
        }
    }

    fn ask(&mut self, prompt: &Path) {
        let (Some(card), Some(jack)) = (self.card, self.jack.clone()) else {
            return;
        };
        let choices = jack.choices();
        if choices.len() < 2 {
            return;
        }
        let spawned = Command::new(prompt)
            .arg("headset")
            .args(choices.iter().map(|choice| choice.name()))
            .stdout(Stdio::piped())
            .spawn();
        let mut child = match spawned {
            Ok(child) => child,
            Err(error) => {
                eprintln!("roof-osd: the headset question didn't open: {error}");
                return;
            }
        };
        self.showing = pidfd_open(Pid::from_child(&child), PidfdFlags::empty()).ok();
        thread::spawn(move || {
            let mut said = String::new();
            if let Some(mut stdout) = child.stdout.take() {
                let _ = stdout.read_to_string(&mut said);
            }
            let _ = child.wait();
            let picked = serde_json::from_str::<serde_json::Value>(&said)
                .ok()
                .and_then(|said| Choice::named(said["device"].as_str()?));
            if let Some(choice) = picked {
                apply::choose(card, jack.ports_for(choice));
            }
        });
    }
}
