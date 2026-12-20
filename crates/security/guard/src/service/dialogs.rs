use std::sync::Arc;

use serde_json::{Value, json};
use zbus::message::Header;
use zbus::{fdo, interface};

use super::showing::{Showing, client_request};
use status::peer::refuse_sandboxed;

pub(crate) const PATH: &str = "/com/lantharos/Roof/Dialogs";
const REFUSAL: &str = "Sandboxed apps can't open portal dialogs";

pub(crate) struct Dialogs(
    pub(crate) Arc<Showing>,
    pub(crate) Arc<crate::permissions::Sharing>,
);

impl Dialogs {
    async fn show(
        &self,
        request: &str,
        asked: Value,
        header: &Header<'_>,
        connection: &zbus::Connection,
    ) -> fdo::Result<Value> {
        refuse_sandboxed(header, connection, REFUSAL).await?;
        self.0
            .show_for(header, connection, request, &["dialog"], Some(&asked))
            .await
    }

    async fn confirm(
        &self,
        request: &str,
        asked: Value,
        header: &Header<'_>,
        connection: &zbus::Connection,
    ) -> fdo::Result<bool> {
        Ok(self.show(request, asked, header, connection).await?["confirmed"] == true)
    }
}

fn text(said: &Value, key: &str) -> String {
    said[key].as_str().unwrap_or_default().to_owned()
}

#[interface(name = "com.lantharos.Roof.Dialogs")]
impl Dialogs {
    #[allow(clippy::too_many_arguments)]
    async fn add_launcher(
        &self,
        request: String,
        app_id: String,
        name: String,
        site: String,
        editable: bool,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &zbus::Connection,
    ) -> fdo::Result<String> {
        let asked =
            json!({"kind":"launcher","appId":app_id,"name":name,"site":site,"editable":editable});
        let said = self.show(&request, asked, &header, connection).await?;
        Ok(text(&said, "name"))
    }

    async fn post_pin(
        &self,
        id: String,
        device: String,
        rejected: bool,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &zbus::Connection,
    ) -> fdo::Result<String> {
        let asked = json!({"kind":"credentials","network":device,"method":"post","rejected":rejected,"fields":[{"name":"pin","kind":"password"}]});
        refuse_sandboxed(&header, connection, REFUSAL).await?;
        let answer = self
            .0
            .show_for(
                &header,
                connection,
                &format!("post:{id}"),
                &["credentials"],
                Some(&asked),
            )
            .await?;
        Ok(text(&answer["values"], "pin"))
    }

    async fn share_account(
        &self,
        request: String,
        app_id: String,
        reason: String,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &zbus::Connection,
    ) -> fdo::Result<bool> {
        let asked = json!({ "kind": "account", "appId": app_id, "reason": reason });
        self.confirm(&request, asked, &header, connection).await
    }

    async fn choose_application(
        &self,
        request: String,
        choices: Vec<String>,
        details: (String, String, String),
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &zbus::Connection,
    ) -> fdo::Result<String> {
        let (last_choice, name, kind) = details;
        let asked = json!({
            "kind": "apps",
            "choices": choices,
            "lastChoice": last_choice,
            "name": name,
            "type": kind,
        });
        let said = self.show(&request, asked, &header, connection).await?;
        Ok(text(&said, "choice"))
    }

    async fn update_choices(
        &self,
        request: String,
        choices: Vec<String>,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &zbus::Connection,
    ) -> fdo::Result<()> {
        refuse_sandboxed(&header, connection, REFUSAL).await?;
        self.0
            .update(&client_request(&header, &request)?, &json!(choices));
        Ok(())
    }

    async fn choose_devices(
        &self,
        request: String,
        app_id: String,
        devices: Vec<(String, String, String, String)>,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &zbus::Connection,
    ) -> fdo::Result<Vec<String>> {
        let devices: Vec<Value> = devices
            .into_iter()
            .map(|(id, model, vendor, serial)| {
                json!({ "id": id, "model": model, "vendor": vendor, "serial": serial })
            })
            .collect();
        let asked = json!({ "kind": "usb", "appId": app_id, "devices": devices });
        let said = self.show(&request, asked, &header, connection).await?;
        Ok(said["devices"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|id| Some(id.as_str()?.to_owned()))
            .collect())
    }

    async fn confirm_wallpaper(
        &self,
        request: String,
        app_id: String,
        picture: String,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &zbus::Connection,
    ) -> fdo::Result<bool> {
        let asked = json!({ "kind": "wallpaper", "appId": app_id, "picture": picture });
        self.confirm(&request, asked, &header, connection).await
    }

    async fn choose_print(
        &self,
        request: String,
        details: String,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &zbus::Connection,
    ) -> fdo::Result<String> {
        let details: Value = serde_json::from_str(&details)
            .map_err(|error| fdo::Error::InvalidArgs(error.to_string()))?;
        let asked = json!({ "kind": "print", "details": details });
        let said = self.show(&request, asked, &header, connection).await?;
        Ok(match said.get("choices") {
            Some(choices) => choices.to_string(),
            None => String::new(),
        })
    }

    async fn turn_pages(
        &self,
        request: String,
        printer: String,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &zbus::Connection,
    ) -> fdo::Result<bool> {
        let asked = json!({ "kind": "turn-pages", "printer": printer });
        self.confirm(&request, asked, &header, connection).await
    }

    async fn allow_tandem(
        &self,
        request: String,
        level: String,
        identity: (String, String),
        window: String,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &zbus::Connection,
    ) -> fdo::Result<(String, String)> {
        let (app, revision) = identity;
        let sender = header.sender().ok_or(zbus::Error::MissingField)?;
        if !status::peer::runs(
            connection,
            sender,
            std::path::Path::new("/usr/libexec/roof/tandem"),
        )
        .await
        {
            return Err(fdo::Error::AccessDenied(i18n::t!(
                crate::L10N,
                "guard-tandem-required"
            )));
        }
        if !window.is_empty() {
            let asked = json!({"kind":"tandem","level":"window","app":app,"window":window});
            let said = self.show(&request, asked, &header, connection).await?;
            return Ok((text(&said, "answer"), String::new()));
        }
        let kind = match level.as_str() {
            "private" => "windows-private",
            "see" => "windows-see",
            "use" => "windows-use",
            _ => return Err(fdo::Error::InvalidArgs(level)),
        };
        if !app.is_empty()
            && let Some(id) = self.1.remembered(&app, kind, &revision)
        {
            return Ok(("always".into(), id));
        }
        let asked = json!({ "kind": "tandem", "level": level, "app":app });
        let said = self.show(&request, asked, &header, connection).await?;
        let answer = text(&said, "answer");
        let id = if answer == "always" && !app.is_empty() {
            self.1.remember(&app, kind, &revision)
        } else {
            String::new()
        };
        Ok((answer, id))
    }

    fn cancel(&self, request: String, #[zbus(header)] header: Header<'_>) -> fdo::Result<()> {
        self.0.cancel(&client_request(&header, &request)?);
        Ok(())
    }

    #[zbus(property(emits_changed_signal = "false"))]
    fn prompting(&self) -> bool {
        self.0.prompting()
    }
}
