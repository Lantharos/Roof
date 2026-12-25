use std::path::Path;

use zbus::Connection;

const ON_TRIAL: &str =
    "/sys/firmware/efi/efivars/LoaderBootCountPath-4a67b082-0a4c-41cf-b6c7-440b29bb8c4f";
const TRUST: &str = "com.lantharos.Trust1";

/// Whether this version of Luft has yet to prove it starts.
pub fn on_trial() -> bool {
    Path::new(ON_TRIAL).exists()
}

pub async fn confirm() -> zbus::Result<()> {
    Connection::system()
        .await?
        .call_method(
            Some(TRUST),
            "/com/lantharos/Trust1",
            Some(TRUST),
            "ConfirmStartup",
            &(),
        )
        .await?;
    Ok(())
}
