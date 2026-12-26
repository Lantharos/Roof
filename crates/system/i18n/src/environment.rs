use std::collections::HashMap;
use std::thread;

use zbus::Connection;

use crate::Chosen;

const FORMATS: [&str; 5] = [
    "LC_TIME",
    "LC_NUMERIC",
    "LC_MONETARY",
    "LC_MEASUREMENT",
    "LC_PAPER",
];

impl Chosen {
    pub fn environment(&self) -> Vec<(String, String)> {
        let mut environment = self.locale();
        let server = if self.input_methods { "@im=ibus" } else { "" };
        environment.push(("XMODIFIERS".to_owned(), server.to_owned()));
        environment
    }

    fn locale(&self) -> Vec<(String, String)> {
        if self.language.is_empty() {
            return Vec::new();
        }
        let messages = match self.language.split_once('.') {
            Some((name, rest)) => format!("{name}{}", rest.find('@').map_or("", |at| &rest[at..])),
            None => self.language.clone(),
        };
        let formats = if self.region.is_empty() {
            &self.language
        } else {
            &self.region
        };
        [
            ("LANGUAGE".to_owned(), messages),
            ("LANG".to_owned(), self.language.clone()),
        ]
        .into_iter()
        .chain(FORMATS.map(|name| (name.to_owned(), formats.clone())))
        .collect()
    }
}

pub fn share_with_apps() {
    let (chosen, changes) = async_channel::unbounded();
    crate::follow(move |language: &Chosen| {
        let _ = chosen.try_send(language.environment());
    });
    thread::Builder::new()
        .name("roof-app-environment".into())
        .spawn(move || {
            let shared = zbus::block_on(async {
                let session = Connection::session().await?;
                while let Ok(environment) = changes.recv().await {
                    share(&session, &environment).await?;
                }
                zbus::Result::Ok(())
            });
            if let Err(error) = shared {
                eprintln!("roof: apps don't get the language and input methods: {error}");
            }
        })
        .expect("threads start");
}

async fn share(session: &Connection, environment: &[(String, String)]) -> zbus::Result<()> {
    let variables: HashMap<&str, &str> = environment
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect();
    session
        .call_method(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            Some("org.freedesktop.DBus"),
            "UpdateActivationEnvironment",
            &(variables,),
        )
        .await?;
    let assignments: Vec<String> = environment
        .iter()
        .map(|(name, value)| format!("{name}={value}"))
        .collect();
    session
        .call_method(
            Some("org.freedesktop.systemd1"),
            "/org/freedesktop/systemd1",
            Some("org.freedesktop.systemd1.Manager"),
            "SetEnvironment",
            &(assignments,),
        )
        .await?;
    Ok(())
}
