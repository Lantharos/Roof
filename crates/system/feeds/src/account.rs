use std::os::fd::BorrowedFd;

use adler::{Feed, Update};
use serde_json::json;
use settings::Person;

pub struct Account;

impl Feed for Account {
    fn fd(&self) -> Option<BorrowedFd<'_>> {
        None
    }

    fn read(&mut self) -> Vec<Update> {
        let Some(person) = Person::current() else {
            return Vec::new();
        };
        let json = json!({
            "user": person.user,
            "name": person.name,
            "icon": person.icon.map(|icon| icon.to_string_lossy().into_owned()),
        });
        vec![Update {
            topic: "account",
            json: json.to_string(),
        }]
    }
}
