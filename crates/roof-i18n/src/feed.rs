use std::os::fd::{AsFd, BorrowedFd, OwnedFd};

use adler::{Feed, Update};
use luft_i18n::{Localizer, SOURCE_LOCALE};
use roof_status::Notifier;
use serde_json::json;

use crate::{Chosen, Locale};

pub struct LocaleFeed {
    notifier: Notifier,
    woken: OwnedFd,
}

impl LocaleFeed {
    pub fn new(localizer: &'static Localizer) -> Result<Self, adler::Error> {
        let (notifier, woken) = Notifier::new()?;
        let publish = {
            let notifier = notifier.clone();
            move |chosen: &Chosen| {
                let locale = Locale::of(chosen);
                localizer.use_locale(locale.language);
                adler::set_launch_environment(chosen.environment());
                notifier.publish("locale", described(localizer, &locale));
            }
        };
        publish(&Chosen::before_account()?);
        crate::follow(publish);
        Ok(Self { notifier, woken })
    }
}

fn described(localizer: &Localizer, locale: &Locale) -> String {
    json!({
        "language": locale.language,
        "formats": locale.formats,
        "messages": localizer.source(locale.language),
        "english": (!locale.is_english()).then(|| localizer.source(SOURCE_LOCALE)),
    })
    .to_string()
}

impl Feed for LocaleFeed {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        Some(self.woken.as_fd())
    }

    fn read(&mut self) -> Vec<Update> {
        self.notifier.drain(&self.woken)
    }
}
