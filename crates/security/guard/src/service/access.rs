use std::sync::Arc;

use zbus::message::Header;
use zbus::{fdo, interface};

use super::callers::refuse_sandboxed;
use super::showing::Showing;

pub(crate) const PATH: &str = "/com/lantharos/Roof/Access";

pub(crate) struct Access(pub(crate) Arc<Showing>);

#[interface(name = "com.lantharos.Roof.Access")]
impl Access {
    async fn ask(
        &self,
        request: String,
        app_id: String,
        words: (String, String, String),
        choices: (String, String, String),
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &zbus::Connection,
    ) -> fdo::Result<bool> {
        refuse_sandboxed(&header, connection, "Sandboxed apps can't ask for access").await?;
        let (title, subtitle, body) = words;
        let (grant, deny, icon) = choices;
        let args = [
            "access", &app_id, &title, &subtitle, &body, &grant, &deny, &icon,
        ];
        Ok(self.0.show(&request, &args, None).await?["allow"] == true)
    }

    fn cancel(&self, request: String) {
        self.0.cancel(&request);
    }
}
