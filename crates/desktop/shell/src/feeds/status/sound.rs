use std::thread;

use serde_json::{Value, json};
use status::pulse;

use super::Notifier;
use crate::audio::{Client, Device, Snapshot};

pub(crate) fn watch(notifier: Notifier) {
    thread::Builder::new()
        .name("roof-sound".into())
        .spawn(move || {
            let followed = pulse::follow(|| {
                let client = Client::connect(c"Roof");
                let connected = client.is_some();
                if let Some(client) = client {
                    client.follow(|snapshot| publish(&notifier, snapshot));
                }
                publish(&notifier, Snapshot::default());
                connected
            });
            if let Err(error) = followed {
                eprintln!("shell: no sound status: {error}");
            }
        })
        .expect("threads start");
}

fn device(device: &Device) -> Value {
    json!({
        "name": device.name,
        "description": device.description,
        "percent": device.percent(),
        "muted": device.muted,
    })
}

fn publish(notifier: &Notifier, snapshot: Snapshot) {
    let sink = snapshot
        .outputs
        .iter()
        .find(|sink| sink.name == snapshot.output);
    let sound = match sink {
        Some(sink) => json!({"present": true, "muted": sink.muted, "percent": sink.percent()}),
        None => json!({"present": false}),
    };
    notifier.publish("sound", sound.to_string());
    let audio = json!({
        "monitor": sink.filter(|s| s.playing(&snapshot.playing)).and_then(|s| s.monitor.as_ref()),
        "output": snapshot.output,
        "input": snapshot.input,
        "outputs": snapshot.outputs.iter().map(device).collect::<Vec<_>>(),
        "inputs": snapshot.inputs.iter().filter(|s| s.monitor.is_none()).map(device).collect::<Vec<_>>(),
    });
    notifier.publish("audio", audio.to_string());
}
