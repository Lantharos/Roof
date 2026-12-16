use std::os::fd::OwnedFd;

use roof_i18n::t;
use zbus::Connection;
use zbus::OwnedFd as BusFd;

pub(super) async fn inhibit(connection: &Connection) -> Option<OwnedFd> {
    let reply = connection
        .call_method(
            Some("org.freedesktop.login1"),
            "/org/freedesktop/login1",
            Some("org.freedesktop.login1.Manager"),
            "Inhibit",
            &(
                "idle",
                "Roof",
                t!(crate::L10N, "quick-settings-awake-reason"),
                "block",
            ),
        )
        .await
        .ok()?;
    let fd: BusFd = reply.body().deserialize().ok()?;
    Some(fd.into())
}
