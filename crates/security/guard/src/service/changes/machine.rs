use serde::Deserialize;
use serde_json::{Value, json};

const ACTIONS: [&str; 10] = [
    "stop", "delete", "run", "read", "write", "open", "drive", "copy", "restore", "change",
];

#[derive(Deserialize)]
struct Command {
    argv: Vec<String>,
    user: Option<String>,
    cwd: Option<String>,
    env: Vec<(String, String)>,
}

/// An argument as a shell would need it, so where each one ends shows.
fn quoted(argument: &str) -> String {
    let plain = !argument.is_empty()
        && argument
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_./:=@%+,".contains(c));
    if plain {
        return argument.to_owned();
    }
    format!("'{}'", argument.replace('\'', r"'\''"))
}

/// What an agent asks to do to a virtual machine, for the prompt that shows it.
pub(super) fn asked(machine: &str, action: &str, detail: &str) -> Option<Value> {
    if !ACTIONS.contains(&action) {
        return None;
    }
    let mut asked = json!({ "kind": "machine", "machine": machine, "action": action });
    if action != "run" {
        asked["detail"] = json!(detail);
        return Some(asked);
    }
    let command: Command = serde_json::from_str(detail).ok()?;
    let line: Vec<String> = command.argv.iter().map(|part| quoted(part)).collect();
    let environment: Vec<String> = command
        .env
        .iter()
        .map(|(name, value)| format!("{name}={}", quoted(value)))
        .collect();
    asked["detail"] = json!(line.join(" "));
    asked["account"] = json!(command.user);
    asked["folder"] = json!(command.cwd);
    asked["environment"] = json!(environment);
    Some(asked)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_shows_where_its_arguments_end_and_what_it_runs_with() {
        let detail = r#"{"argv":["sh","-c","rm -rf 'a b'"],"user":null,"cwd":"/root","env":[["LD_PRELOAD","/tmp/x y.so"]]}"#;
        let asked = asked("Work", "run", detail).unwrap();
        assert_eq!(asked["detail"], r"sh -c 'rm -rf '\''a b'\'''");
        assert_eq!(asked["account"], Value::Null);
        assert_eq!(asked["folder"], "/root");
        assert_eq!(asked["environment"], json!(["LD_PRELOAD='/tmp/x y.so'"]));
    }
}
