use zbus::Connection;

const SYSTEMD: &str = "org.freedesktop.systemd1";
const SYSTEMD_PATH: &str = "/org/freedesktop/systemd1";
const MANAGER: &str = "org.freedesktop.systemd1.Manager";
const APP_PREFIXES: [&str; 4] = ["kestrel-", "flatpak-", "glib-", "gnome-"];
const SIGKILL: i32 = 9;

pub(crate) struct Holder {
    pub(crate) app: Option<String>,
    pub(crate) name: Option<String>,
}

fn unescaped(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut rest = name;
    while let Some(at) = rest.find("\\x") {
        out.push_str(&rest[..at]);
        let code = rest
            .get(at + 2..at + 4)
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        match code {
            Some(code) => {
                out.push(char::from(code));
                rest = &rest[at + 4..];
            }
            None => {
                out.push_str("\\x");
                rest = &rest[at + 2..];
            }
        }
    }
    out + rest
}

pub(crate) fn app_of(unit: &str) -> Option<String> {
    let named = unit.strip_prefix("app-")?;
    let named = APP_PREFIXES
        .iter()
        .find_map(|prefix| named.strip_prefix(prefix))
        .unwrap_or(named);
    let id = if let Some(scope) = named.strip_suffix(".scope") {
        let (id, number) = scope.rsplit_once('-')?;
        number
            .chars()
            .all(|digit| digit.is_ascii_digit())
            .then_some(id)?
    } else {
        let service = named.strip_suffix(".service")?;
        let (id, _) = service.rsplit_once('@')?;
        id
    };
    Some(unescaped(id))
}

fn container(unit: &str) -> bool {
    unit.strip_prefix("libpod-")
        .and_then(|rest| rest.strip_suffix(".scope"))
        .is_some_and(|id| !id.is_empty() && id.chars().all(|digit| digit.is_ascii_hexdigit()))
}

pub(crate) fn holder_of_unit(unit: &str) -> Holder {
    let Some(id) = app_of(unit) else {
        let name = (!container(unit)).then(|| {
            unit.trim_end_matches(".scope")
                .trim_end_matches(".service")
                .to_owned()
        });
        return Holder { app: None, name };
    };
    let found = adler_apps::find_app(&id);
    Holder {
        name: Some(
            found
                .as_ref()
                .map_or_else(|| id.clone(), |found| found.name.clone()),
        ),
        app: found.map(|_| id),
    }
}

pub(crate) fn holder(unit: &str, app: &str, name: &str) -> Holder {
    let found = (!app.is_empty())
        .then(|| adler_apps::find_app(app))
        .flatten();
    if found.is_some() || !name.is_empty() {
        let name = if name.is_empty() {
            found.as_ref().map(|found| found.name.clone())
        } else {
            Some(name.to_owned())
        };
        return Holder {
            app: found.map(|_| app.trim_end_matches(".desktop").to_owned()),
            name,
        };
    }
    holder_of_unit(unit)
}

pub(crate) fn icon(holder: &Holder) -> String {
    holder
        .app
        .as_deref()
        .and_then(adler_apps::find_app)
        .and_then(|found| found.icon)
        .map_or_else(
            || "dialog-warning-symbolic".into(),
            |icon| icon.to_string_lossy().into_owned(),
        )
}

pub(crate) async fn kill(bus: &Connection, unit: &str) {
    if let Err(error) = bus
        .call_method(
            Some(SYSTEMD),
            SYSTEMD_PATH,
            Some(MANAGER),
            "KillUnit",
            &(unit, "all", SIGKILL),
        )
        .await
    {
        eprintln!("notices: {unit} wasn't force quit: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::app_of;

    #[test]
    fn names_the_app_a_unit_runs() {
        assert_eq!(
            app_of("app-flatpak-org.gnome.TextEditor-1234.scope").as_deref(),
            Some("org.gnome.TextEditor")
        );
        assert_eq!(
            app_of("app-kestrel-com.lantharos.rover-77.scope").as_deref(),
            Some("com.lantharos.rover")
        );
        assert_eq!(
            app_of("app-gnome-org.gnome.Ptyxis@abc.service").as_deref(),
            Some("org.gnome.Ptyxis")
        );
        assert_eq!(
            app_of("app-com.example.My\\x2dApp-5.scope").as_deref(),
            Some("com.example.My-App")
        );
        assert_eq!(app_of("libpod-0123abcd.scope"), None);
    }
}
