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
    input: bool,
}

/// Text with the characters that hide or reorder what's around them written out.
fn visible(text: &str) -> String {
    text.chars()
        .flat_map(|c| {
            let hidden = (c.is_control() && c != '\n')
                || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}');
            let written = hidden.then(|| c.escape_unicode());
            written.into_iter().flatten().chain((!hidden).then_some(c))
        })
        .collect()
}

/// An argument as a shell would need it, so where each one ends shows.
fn quoted(argument: &str) -> String {
    let argument = visible(argument);
    let plain = !argument.is_empty()
        && argument
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_./:=@%+,".contains(c));
    if plain {
        return argument;
    }
    format!("'{}'", argument.replace('\'', r"'\''"))
}

/// The same on one line, for what's shown as a fact of its own.
fn quoted_line(text: &str) -> String {
    quoted(&text.replace('\n', r"\n"))
}

/// What an agent asks to do to a virtual machine, for the prompt that shows it.
pub(super) fn asked(machine: &str, action: &str, detail: &str) -> Option<Value> {
    if !ACTIONS.contains(&action) {
        return None;
    }
    let mut asked = json!({ "kind": "machine", "machine": machine, "action": action });
    if action != "run" {
        asked["detail"] = json!(visible(detail));
        return Some(asked);
    }
    let command: Command = serde_json::from_str(detail).ok()?;
    let line: Vec<String> = command.argv.iter().map(|part| quoted(part)).collect();
    let environment: Vec<String> = command
        .env
        .iter()
        .map(|(name, value)| format!("{}={}", quoted_line(name), quoted_line(value)))
        .collect();
    asked["detail"] = json!(line.join(" "));
    asked["account"] = json!(command.user.as_deref().map(quoted_line));
    asked["folder"] = json!(command.cwd.as_deref().map(quoted_line));
    asked["environment"] = json!(environment);
    asked["input"] = json!(command.input);
    Some(asked)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_shows_where_its_arguments_end_and_what_it_runs_with() {
        let detail = r#"{"argv":["sh","-c","rm -rf 'a b'"],"user":null,"cwd":"/root","env":[["LD_PRELOAD","/tmp/x y.so"]],"input":true}"#;
        let asked = asked("Work", "run", detail).unwrap();
        assert_eq!(asked["detail"], r"sh -c 'rm -rf '\''a b'\'''");
        assert_eq!(asked["account"], Value::Null);
        assert_eq!(asked["folder"], "/root");
        assert_eq!(asked["environment"], json!(["LD_PRELOAD='/tmp/x y.so'"]));
        assert_eq!(asked["input"], true);
    }

    #[test]
    fn a_command_cant_pass_part_of_itself_off_as_something_else() {
        let detail = r#"{"argv":["ls","\u202egnp.sh"],"user":null,"cwd":"/tmp\nRuns as luft","env":[],"input":false}"#;
        let asked = asked("Work", "run", detail).unwrap();
        assert_eq!(asked["detail"], r"ls '\u{202e}gnp.sh'");
        assert_eq!(asked["folder"], r"'/tmp\nRuns as luft'");
    }
}
