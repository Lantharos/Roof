use zbus::Connection;

const SESSION_MANAGER: &str = "org.gnome.SessionManager";
const PATH: &str = "/org/gnome/SessionManager";
const APP: &str = "com.lantharos.Roof";

pub(crate) const SUSPEND: u32 = 4;
pub(crate) const IDLE: u32 = 8;

/// Holds off what the flags name until the returned cookie is given to `release`.
pub(crate) async fn inhibit(session: &Connection, reason: String, flags: u32) -> zbus::Result<u32> {
    session
        .call_method(
            Some(SESSION_MANAGER),
            PATH,
            Some(SESSION_MANAGER),
            "Inhibit",
            &(APP, 0u32, reason, flags),
        )
        .await?
        .body()
        .deserialize()
}

pub(crate) async fn release(session: &Connection, cookie: u32) -> zbus::Result<()> {
    session
        .call_method(
            Some(SESSION_MANAGER),
            PATH,
            Some(SESSION_MANAGER),
            "Uninhibit",
            &(cookie,),
        )
        .await
        .map(drop)
}
