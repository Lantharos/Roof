use crate::audio::Client;

pub(super) fn choose(card: u32, [output, input]: [Option<&str>; 2]) {
    let Some(mut client) = Client::connect(c"Roof headset") else {
        eprintln!("shell: the sound server isn't there to switch to the headset");
        return;
    };
    if let Some(port) = output {
        client.select(card, port, true);
    }
    if let Some(port) = input {
        client.select(card, port, false);
    }
}
