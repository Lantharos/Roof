use super::{Actions, Desktop, Fields, Variant, glib};
use crate::L10N;
use gio::prelude::*;
use i18n::t;

const HANDLER: &str = "org.gtk.MountOperationHandler";
const SESSION: &str = "org.gnome.SessionManager";
const SESSION_PATH: &str = "/org/gnome/SessionManager";
const HANDLER_PATH: &str = "/org/gtk/MountOperationHandler";
const INTERFACE: &str = "org.Gtk.MountOperationHandler";
const DISKS: &str = "com.lantharos.disks.desktop";

pub(super) fn watch(desk: &Desktop) -> gio::VolumeMonitor {
    let monitor = gio::VolumeMonitor::get();
    let desk = desk.clone();
    let mount = move |volume: &gio::Volume, interactive: bool| {
        if !volume.should_automount() || !volume.can_mount() || volume.get_mount().is_some() {
            return;
        }
        let desk = desk.clone();
        let volume = volume.clone();
        glib::spawn_future_local(async move {
            if can_mount(&desk).await && volume.get_mount().is_none() {
                attach(desk, volume, interactive).await;
            }
        });
    };
    for volume in monitor.volumes() {
        mount(&volume, false);
    }
    monitor.connect_volume_added(move |_, volume| mount(volume, true));
    monitor
}

async fn can_mount(desk: &Desktop) -> bool {
    let call = |interface: &str, method: &str, args: Variant| {
        desk.bus.call_future(
            Some(SESSION),
            SESSION_PATH,
            interface,
            method,
            Some(&args),
            None,
            gio::DBusCallFlags::NONE,
            -1,
        )
    };
    let active = call(
        "org.freedesktop.DBus.Properties",
        "Get",
        (SESSION, "SessionIsActive").to_variant(),
    )
    .await;
    if !active.is_ok_and(|v| v.child_get::<Variant>(0).get::<bool>() == Some(true)) {
        return false;
    }
    call(SESSION, "IsInhibited", (16u32,).to_variant())
        .await
        .is_ok_and(|v| !v.child_get::<bool>(0))
}

async fn attach(desk: Desktop, volume: gio::Volume, interactive: bool) {
    let cancel = gio::Cancellable::new();
    let removed = volume.connect_removed({
        let cancel = cancel.clone();
        move |_| cancel.cancel()
    });
    let mut retry = false;
    loop {
        let op = interactive.then(|| operation(&desk, retry));
        let (tx, rx) = async_channel::bounded(1);
        volume.mount(
            gio::MountMountFlags::NONE,
            op.as_ref(),
            Some(&cancel),
            move |res| {
                let _ = tx.try_send(res);
            },
        );
        match rx.recv().await {
            Ok(Ok(())) => {
                if interactive && let Some(mount) = volume.get_mount() {
                    announce(&desk, mount).await;
                }
            }
            Ok(Err(error))
                if interactive
                    && !cancel.is_cancelled()
                    && [
                        "No key available",
                        "Incorrect passphrase",
                        "Failed to load device's parameters",
                    ]
                    .iter()
                    .any(|part| error.message().contains(part)) =>
            {
                retry = true;
                continue;
            }
            Ok(Err(error))
                if interactive
                    && ![
                        gio::IOErrorEnum::Cancelled,
                        gio::IOErrorEnum::FailedHandled,
                        gio::IOErrorEnum::AlreadyMounted,
                    ]
                    .iter()
                    .any(|kind| error.matches(*kind)) =>
            {
                eprintln!("shell: a drive can't be opened: {error}");
                report(&desk, &volume).await;
            }
            _ => {}
        }
        break;
    }
    volume.disconnect(removed);
}

fn operation(desk: &Desktop, retry: bool) -> gio::MountOperation {
    let operation = gio::MountOperation::new();
    let bus = desk.bus.clone();
    operation.connect_ask_password(move |op, message, user, domain, flags| {
        op.stop_signal_emission_by_name("ask-password");
        let prompt;
        let message = if retry {
            let title = message.lines().next().unwrap_or_default();
            prompt = format!("{title}\n{}", t!(L10N, "drive-unlock-retry"));
            &prompt
        } else {
            message
        };
        let args = (
            "volume",
            message,
            "drive-harddisk",
            user,
            domain,
            flags.bits(),
        )
            .to_variant();
        ask(op, &bus, "AskPassword", args);
    });
    let bus = desk.bus.clone();
    operation.connect_local("ask-question", false, move |args| {
        let op = args[0].get::<gio::MountOperation>().ok()?;
        let message = args[1].get::<String>().ok()?;
        let choices = args[2].get::<Vec<String>>().ok()?;
        op.stop_signal_emission_by_name("ask-question");
        ask(
            &op,
            &bus,
            "AskQuestion",
            ("volume", message, "drive-harddisk", choices).to_variant(),
        );
        None
    });
    let bus = desk.bus.clone();
    operation.connect_aborted(move |_| {
        bus.call(
            Some(HANDLER),
            HANDLER_PATH,
            INTERFACE,
            "Close",
            None,
            None,
            gio::DBusCallFlags::NONE,
            -1,
            gio::Cancellable::NONE,
            |_| {},
        );
    });
    operation
}

fn ask(op: &gio::MountOperation, bus: &gio::DBusConnection, method: &str, args: Variant) {
    let op = op.clone();
    bus.call(
        Some(HANDLER),
        HANDLER_PATH,
        INTERFACE,
        method,
        Some(&args),
        None,
        gio::DBusCallFlags::NONE,
        i32::MAX,
        gio::Cancellable::NONE,
        move |reply| {
            let Some((0, fields)) = reply.ok().and_then(|v| v.get::<(u32, Fields)>()) else {
                return op.reply(gio::MountOperationResult::Aborted);
            };
            let text = |key: &str| fields.get(key).and_then(|v| v.str());
            let yes = |key: &str| {
                fields
                    .get(key)
                    .and_then(|v| v.get::<bool>())
                    .unwrap_or(false)
            };
            if let Some(choice) = fields.get("choice").and_then(|v| v.get::<i32>()) {
                op.set_choice(choice);
            } else {
                op.set_username(text("username"));
                op.set_domain(text("domain"));
                op.set_password(text("password"));
                op.set_anonymous(yes("anonymous"));
                op.set_password_save(
                    if fields.get("password_save").and_then(|v| v.get::<u32>()) == Some(2) {
                        gio::PasswordSave::Permanently
                    } else {
                        gio::PasswordSave::Never
                    },
                );
                op.set_pim(fields.get("pim").and_then(|v| v.get()).unwrap_or_default());
                op.set_is_tcrypt_hidden_volume(yes("hidden_volume"));
                op.set_is_tcrypt_system_volume(yes("system_volume"));
            }
            op.reply(gio::MountOperationResult::Handled);
        },
    );
}

async fn report(desk: &Desktop, volume: &gio::Volume) {
    let disks = gio::AppInfo::all()
        .into_iter()
        .find(|app| app.id().is_some_and(|id| id == DISKS));
    let mut buttons = Actions::new();
    if let Some(disks) = disks
        && let Some(device) = volume.identifier(gio::VOLUME_IDENTIFIER_KIND_UNIX_DEVICE)
    {
        buttons.push(open_with(disks, gio::File::for_path(device).uri()));
    }
    let id = desk
        .notify(
            0,
            "drive-harddisk",
            t!(L10N, "drive-failed", driveName = volume.name().to_string()),
            t!(L10N, "drive-failed-why"),
            buttons,
        )
        .await;
    let desk = desk.clone();
    volume.connect_removed(move |_| desk.close(id));
}

fn open_with(app: gio::AppInfo, uri: glib::GString) -> (String, Box<dyn FnOnce()>) {
    (
        t!(L10N, "autorun-open-with", appName = app.name().to_string()),
        Box::new(move || {
            let _ = app.launch_uris(&[&uri], gio::AppLaunchContext::NONE);
        }),
    )
}

async fn announce(desk: &Desktop, mount: gio::Mount) {
    let uri = mount.root().uri();
    if !uri.starts_with("file:") {
        return;
    }
    let mut apps = vec![];
    for kind in mount
        .guess_content_type_future(false)
        .await
        .unwrap_or_default()
        .iter()
        .map(|s| s.as_str())
        .chain(["inode/directory"])
    {
        if let Some(app) = gio::AppInfo::default_for_type(kind, false)
            && !apps.contains(&app)
        {
            apps.push(app)
        }
    }
    let buttons = apps
        .into_iter()
        .take(3)
        .map(|app| open_with(app, uri.clone()))
        .collect();
    let id = desk
        .notify(
            0,
            "drive-harddisk",
            t!(
                L10N,
                "autorun-connected",
                driveName = mount.name().to_string()
            ),
            t!(L10N, "autorun-ready"),
            buttons,
        )
        .await;
    let desk = desk.clone();
    mount.connect_unmounted(move |_| desk.close(id));
}
