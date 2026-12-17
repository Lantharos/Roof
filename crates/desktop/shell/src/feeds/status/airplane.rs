use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::thread;

use super::Notifier;

const DEVICE: &str = "/dev/rfkill";
const EVENT: usize = 8;
const REMOVED: u8 = 1;

pub(crate) fn watch(notifier: Notifier) {
    thread::Builder::new()
        .name("roof-airplane".into())
        .spawn(move || {
            if let Err(error) = follow(&notifier) {
                eprintln!("shell: no airplane status: {error}");
            }
        })
        .expect("threads start");
}

fn follow(notifier: &Notifier) -> std::io::Result<()> {
    let mut device = File::open(DEVICE)?;
    let mut blocked: HashMap<u32, bool> = HashMap::new();
    let mut event = [0u8; 64];
    loop {
        let read = device.read(&mut event)?;
        if read < EVENT {
            continue;
        }
        let index = u32::from_ne_bytes([event[0], event[1], event[2], event[3]]);
        if event[5] == REMOVED {
            blocked.remove(&index);
        } else {
            blocked.insert(index, event[6] != 0);
        }
        let airplane = !blocked.is_empty() && blocked.values().all(|&soft| soft);
        notifier.publish("radios", (!blocked.is_empty()).to_string());
        notifier.publish("airplane", airplane.to_string());
    }
}
