mod apps;
mod board;
mod buses;
mod graph;

use std::os::fd::{AsFd, BorrowedFd, OwnedFd};

use adler::{Feed, Update};
use feeds::Notifier;
use serde::Deserialize;
use zbus::Connection;

use board::Board;
use graph::Graphs;

#[derive(Deserialize)]
struct Asked {
    stop: Vec<String>,
}

/// What apps use the cameras, the microphones and the screen, for the
/// privacy indicator, and stopping them.
pub(crate) struct Privacy {
    notifier: Notifier,
    woken: OwnedFd,
    graphs: Graphs,
    bus: Connection,
}

impl Privacy {
    pub(crate) fn start() -> Result<Self, adler::Error> {
        let (notifier, woken) = Notifier::new()?;
        let board = Board::new(notifier.clone());
        let bus = zbus::block_on(Connection::session())?;
        let graphs = graph::watch(board.clone());
        buses::follow(bus.clone(), board);
        Ok(Self {
            notifier,
            woken,
            graphs,
            bus,
        })
    }

    fn stop(&self, id: &str) {
        if let Some(node) = id.strip_prefix("node:").and_then(|node| node.parse().ok()) {
            self.graphs.stop(node);
        } else if let Some(share) = id.strip_prefix("share:") {
            buses::stop_share(&self.bus, share.to_owned());
        }
    }
}

impl Feed for Privacy {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.woken.as_fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.notifier.drain(&self.woken)
    }

    fn receive(&mut self, topic: &str, json: &str) -> bool {
        if topic != "privacy" {
            return false;
        }
        if let Ok(asked) = serde_json::from_str::<Asked>(json) {
            for id in &asked.stop {
                self.stop(id);
            }
        }
        false
    }
}
