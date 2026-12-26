use std::error::Error;
use std::thread;

use async_io::Async;
use futures_lite::{StreamExt, future};
use luft_i18n::Localizer;
use settings::Watcher;
use status::bus::property;
use zbus::{Connection, MatchRule, MessageStream, OwnedObjectPath};

use crate::{Chosen, Locale};

const ACCOUNTS: &str = "org.freedesktop.Accounts";
const ACCOUNTS_PATH: &str = "/org/freedesktop/Accounts";
const USER: &str = "org.freedesktop.Accounts.User";

pub fn follow(mut changed: impl FnMut(&Chosen) + Send + 'static) {
    thread::Builder::new()
        .name("roof-language".into())
        .spawn(move || {
            if let Err(error) = zbus::block_on(watch(&mut changed)) {
                eprintln!("roof: the chosen language isn't followed: {error}");
            }
        })
        .expect("threads start");
}

pub fn translate(localizer: &'static Localizer) {
    localizer.use_locale(Locale::of(&Chosen::default()).language);
    follow(|chosen| localizer.use_locale(Locale::of(chosen).language));
}

struct Account {
    connection: Connection,
    path: OwnedObjectPath,
    changes: MessageStream,
}

impl Account {
    async fn find() -> zbus::Result<Self> {
        let connection = Connection::system().await?;
        let path: OwnedObjectPath = connection
            .call_method(
                Some(ACCOUNTS),
                ACCOUNTS_PATH,
                Some("org.freedesktop.Accounts"),
                "FindUserById",
                &(i64::from(rustix::process::getuid().as_raw())),
            )
            .await?
            .body()
            .deserialize()?;
        let rule = MatchRule::builder()
            .sender(ACCOUNTS)
            .path(path.clone())
            .build()?;
        let changes = MessageStream::for_match_rule(rule, &connection, None).await?;
        Ok(Self {
            connection,
            path,
            changes,
        })
    }

    async fn language(&self) -> String {
        property::<String>(&self.connection, ACCOUNTS, &self.path, USER, "Language")
            .await
            .unwrap_or_default()
    }
}

async fn watch(changed: &mut impl FnMut(&Chosen)) -> Result<(), Box<dyn Error + Send + Sync>> {
    let settings = Async::new(Watcher::new()?)?;
    let mut account = Account::find()
        .await
        .inspect_err(|error| eprintln!("roof: no account language: {error}"))
        .ok();
    enum Source {
        Account,
        Settings,
    }
    let stored = settings.get_ref().snapshot();
    let mut chosen = Chosen {
        language: match &account {
            Some(account) => account.language().await,
            None => String::new(),
        },
        region: stored.region(),
        input_methods: stored.has_input_methods(),
    };
    let mut shown = None;
    loop {
        if shown.as_ref() != Some(&chosen) {
            changed(&chosen);
            shown = Some(chosen.clone());
        }
        let account_changed = async {
            match &mut account {
                Some(account) => {
                    if account.changes.next().await.is_none() {
                        future::pending::<Source>().await
                    } else {
                        Source::Account
                    }
                }
                None => future::pending::<Source>().await,
            }
        };
        let settings_changed = async {
            let _ = settings.readable().await;
            settings.get_ref().drain();
            Source::Settings
        };
        match future::or(account_changed, settings_changed).await {
            Source::Account => {
                if let Some(account) = &account {
                    chosen.language = account.language().await;
                }
            }
            Source::Settings => {
                let stored = settings.get_ref().snapshot();
                chosen.region = stored.region();
                chosen.input_methods = stored.has_input_methods();
            }
        }
    }
}
