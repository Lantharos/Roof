use super::{
    Agent, Fields, INTERACTION, REQUEST_NEW, Refusal, Values, cancelled, dictionary, string,
    unavailable,
};
use async_process::{Command, Stdio};
use futures_lite::{
    StreamExt,
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
};
use gio::glib::{KeyFile, KeyFileFlags};
use serde_json::{Value, json};

pub(super) struct Vpn<'a> {
    pub agent: &'a Agent,
    pub id: &'a str,
    pub uuid: &'a str,
    pub name: &'a str,
    pub hints: &'a [String],
    pub flags: u32,
}

fn plugin(service: &str) -> Option<String> {
    let files = std::fs::read_dir("/usr/lib/NetworkManager/VPN").ok()?;
    files.flatten().find_map(|file| {
        let config = KeyFile::new();
        config
            .load_from_file(file.path(), KeyFileFlags::NONE)
            .ok()?;
        if config.string("VPN Connection", "service").ok()? != service
            || !config.boolean("GNOME", "supports-external-ui-mode").ok()?
        {
            return None;
        }
        let path = config.string("GNOME", "auth-dialog").ok()?;
        let file = std::fs::canonicalize(path.as_str()).ok()?;
        (file.starts_with("/usr/")
            && file.is_file()
            && rustix::fs::access(&file, rustix::fs::Access::EXEC_OK).is_ok())
        .then(|| file.to_string_lossy().into_owned())
    })
}

impl Vpn<'_> {
    pub(super) async fn run(&self, fields: &Fields, known: Values) -> Result<Values, Refusal> {
        let service = string(fields, "service-type").ok_or_else(unavailable)?;
        let data = dictionary(fields, "data");
        if service == "org.freedesktop.NetworkManager.openconnect" {
            if self.flags & INTERACTION == 0 {
                return Ok(Values::new());
            }
            return self.openconnect(data, known).await;
        }
        let mut message = String::new();
        let mut form = Vec::new();
        let mut answers = Values::new();
        if let Some(program) = plugin(service) {
            let mut command = Command::new(program);
            command.args([
                "-u",
                self.uuid,
                "-n",
                self.name,
                "-s",
                service,
                "--external-ui-mode",
            ]);
            if self.flags & INTERACTION != 0 {
                command.arg("-i");
            }
            if self.flags & REQUEST_NEW != 0 {
                command.arg("-r");
            }
            for hint in self.hints {
                command.args(["-t", hint]);
            }
            let mut input = String::new();
            for (kind, pairs) in [("DATA", data), ("SECRET", known)] {
                for (key, value) in pairs {
                    input.push_str(&format!("{kind}_KEY={key}\n{kind}_VAL={value}\n\n"));
                }
            }
            input.push_str("DONE\n\n");
            let mut child = command
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .kill_on_drop(true)
                .spawn()
                .map_err(|_| unavailable())?;
            let written = child
                .stdin
                .take()
                .unwrap()
                .write_all(input.as_bytes())
                .await;
            crate::service::showing::forget(unsafe { input.as_bytes_mut() });
            written.map_err(|_| unavailable())?;
            let mut output = child.output().await.map_err(|_| unavailable())?;
            if !output.status.success() {
                crate::service::showing::forget(&mut output.stdout);
                return Err(unavailable());
            }
            if output.stdout.is_empty() {
                return Ok(answers);
            }
            let config = KeyFile::new();
            let loaded = std::str::from_utf8(&output.stdout)
                .ok()
                .and_then(|text| config.load_from_data(text, KeyFileFlags::NONE).ok());
            crate::service::showing::forget(&mut output.stdout);
            if loaded.is_none() {
                return Err(unavailable());
            }
            const UI: &str = "VPN Plugin UI";
            if config.integer(UI, "Version") != Ok(2) {
                return Err(unavailable());
            }
            message = config
                .string(UI, "Description")
                .unwrap_or_default()
                .to_string();
            for key in config.groups().iter().filter(|k| k.as_str() != UI) {
                let value = config.string(key, "Value").unwrap_or_default();
                if config.boolean(key, "ShouldAsk").unwrap_or(false) {
                    let label = config.string(key, "Label").unwrap_or_default();
                    let kind = if config.boolean(key, "IsSecret").unwrap_or(true) {
                        "password"
                    } else {
                        "text"
                    };
                    form.push(json!({"name":key.as_str(),"kind":kind,"label":label.trim_end_matches(':'),"value":value.as_str()}));
                } else if !value.is_empty() {
                    answers.insert(key.to_string(), value.to_string());
                }
            }
        } else {
            let mut needed = Vec::new();
            for hint in self.hints {
                if let Some(text) = hint.strip_prefix("x-vpn-message:") {
                    message = text.into()
                } else if !hint.starts_with("x-") {
                    needed.push(hint.as_str())
                }
            }
            if needed.is_empty() {
                for (setting, flags) in &data {
                    if let Some(key) = setting.strip_suffix("-flags")
                        && matches!(flags.as_str(), "1" | "2" | "3")
                    {
                        if flags == "1"
                            && self.flags & REQUEST_NEW == 0
                            && let Some(value) = known.get(key)
                        {
                            answers.insert(key.into(), value.clone());
                        } else {
                            needed.push(key)
                        }
                    }
                }
            }
            form.extend(
                needed
                    .into_iter()
                    .map(|key| json!({"name":key,"kind":"password"})),
            );
        }
        if !form.is_empty() && self.flags & INTERACTION != 0 {
            answers.extend(self.agent.ask(self.id,json!({"kind":"credentials","network":self.name,"method":"vpn","message":message,"fields":form})).await?);
        }
        Ok(answers)
    }

    async fn openconnect(&self, data: Values, known: Values) -> Result<Values, Refusal> {
        let mut child = Command::new("/usr/libexec/kestrel-openconnect")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|_| unavailable())?;
        let mut stdin = child.stdin.take().unwrap();
        let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
        let mut reply = Some(json!({"data":data,"secrets":known}));
        loop {
            if let Some(sent) = reply.take() {
                stdin
                    .write_all(format!("{sent}\n").as_bytes())
                    .await
                    .map_err(|_| unavailable())?;
            }
            let line = lines
                .next()
                .await
                .and_then(Result::ok)
                .ok_or_else(unavailable)?;
            let mut result: Value = serde_json::from_str(&line).map_err(|_| unavailable())?;
            match result["type"].as_str() {
                Some("form" | "certificate") => {
                    let certificate = result["type"] == "certificate";
                    result["kind"] = json!("credentials");
                    result["method"] = json!("vpn");
                    result["network"] = json!(self.name);
                    if certificate {
                        result["fields"] = json!([]);
                    }
                    let values = self.agent.ask(self.id, result).await?;
                    reply = Some(if certificate {
                        json!({"accept":true})
                    } else {
                        json!({"values":values})
                    });
                }
                Some("browse") => {
                    let url = result["uri"]
                        .as_str()
                        .filter(|url| url.starts_with("https://"))
                        .ok_or_else(unavailable)?;
                    Command::new("xdg-open")
                        .arg(url)
                        .spawn()
                        .map_err(|_| unavailable())?;
                }
                Some("done") => {
                    return serde_json::from_value(result["secrets"].take())
                        .map_err(|_| unavailable());
                }
                _ => return Err(cancelled()),
            }
        }
    }
}
