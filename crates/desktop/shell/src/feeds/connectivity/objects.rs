use std::collections::{BTreeMap, HashMap};

use status::bus;
use status::signals::Signals;
use zbus::message::Type;
use zbus::{Connection, MatchRule, Message, OwnedObjectPath, OwnedVariant};

const MANAGER: &str = "org.freedesktop.DBus.ObjectManager";

pub(super) type Properties = HashMap<String, OwnedVariant>;
type Interfaces = HashMap<String, Properties>;
type Listed = BTreeMap<String, Interfaces>;

/// A service that lists its objects, and the interfaces and properties of them that are used here.
pub(super) struct Service {
    pub(super) name: &'static str,
    pub(super) root: &'static str,
    pub(super) used: &'static [(&'static str, &'static [&'static str])],
}

/// A copy of a service's objects that its signals keep up to date.
pub(super) struct Objects {
    service: &'static Service,
    connection: Connection,
    signals: Signals,
    signal: Option<&'static str>,
    listed: Listed,
    outdated: bool,
}

impl Service {
    pub(super) async fn list(&self, connection: &Connection) -> Listed {
        let reply = connection
            .call_method(
                Some(self.name),
                self.root,
                Some(MANAGER),
                "GetManagedObjects",
                &(),
            )
            .await;
        let listed: HashMap<OwnedObjectPath, Interfaces> = reply
            .and_then(|reply| reply.body().deserialize())
            .unwrap_or_default();
        listed
            .into_iter()
            .map(|(path, interfaces)| (path.to_string(), self.pick(interfaces)))
            .filter(|(_, interfaces)| !interfaces.is_empty())
            .collect()
    }

    fn pick(&self, mut interfaces: Interfaces) -> Interfaces {
        interfaces.retain(|name, properties| {
            let used = self.properties(name);
            properties.retain(|name, _| used.is_some_and(|used| used.contains(&name.as_str())));
            used.is_some()
        });
        interfaces
    }

    fn properties(&self, interface: &str) -> Option<&'static [&'static str]> {
        let (_, properties) = self.used.iter().find(|(name, _)| *name == interface)?;
        Some(properties)
    }
}

impl Objects {
    /// Follows a service, along with a signal of its objects that isn't about their properties.
    pub(super) async fn follow(
        connection: Connection,
        service: &'static Service,
        signal: Option<(&'static str, &'static str)>,
    ) -> zbus::Result<Self> {
        let listing = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender(service.name)
            .interface(MANAGER)
            .build()?;
        let rules = [
            bus::owner(service.name)?,
            listing,
            bus::changes(service.name)?,
        ];
        let mut signals = Signals::follow(&connection, rules).await?;
        if let Some((interface, member)) = signal {
            let rule = MatchRule::builder()
                .msg_type(Type::Signal)
                .sender(service.name)
                .interface(interface)
                .member(member)
                .build()?;
            signals.add(&connection, rule).await?;
        }
        let listed = signals.during(service.list(&connection)).await;
        Ok(Self {
            service,
            connection,
            signals,
            signal: signal.map(|(_, member)| member),
            listed,
            outdated: false,
        })
    }

    /// Calls something on the connection that the signals come in on.
    pub(super) async fn during<T>(&mut self, call: impl Future<Output = T>) -> T {
        self.signals.during(call).await
    }

    pub(super) fn get(&self, path: &str, interface: &str) -> Option<&Properties> {
        self.listed.get(path)?.get(interface)
    }

    pub(super) fn having(&self, interface: &str) -> impl Iterator<Item = (&str, &Properties)> {
        self.listed
            .iter()
            .filter_map(move |(path, found)| Some((path.as_str(), found.get(interface)?)))
    }

    /// Waits until something that's used changed, and returns the other signals that came.
    pub(super) async fn changed(&mut self) -> zbus::Result<Vec<Message>> {
        loop {
            let mut others = Vec::new();
            let mut changed = self.outdated;
            if !self.outdated {
                for signal in self.signals.changed().await? {
                    let member = signal.header().member().map(|member| member.to_string());
                    if self.signal.is_some() && member.as_deref() == self.signal {
                        others.push(signal);
                    } else {
                        changed |= self.apply(&signal).unwrap_or(false);
                    }
                }
            }
            if self.outdated {
                let listing = self.service.list(&self.connection);
                self.listed = self.signals.during(listing).await;
                self.outdated = false;
            }
            if changed || !others.is_empty() {
                return Ok(others);
            }
        }
    }
}

impl Objects {
    /// Takes a signal over, and returns whether that changed something.
    fn apply(&mut self, signal: &Message) -> Option<bool> {
        let header = signal.header();
        let body = signal.body();
        match header.member()?.as_str() {
            "NameOwnerChanged" => {
                let (_, _, owner): (&str, &str, &str) = body.deserialize().ok()?;
                self.outdated = !owner.is_empty();
                self.listed.clear();
                Some(true)
            }
            "InterfacesAdded" => {
                let (path, interfaces) = body.deserialize::<(OwnedObjectPath, _)>().ok()?;
                let added = self.service.pick(interfaces);
                let changed = !added.is_empty();
                if changed {
                    self.listed
                        .entry(path.to_string())
                        .or_default()
                        .extend(added);
                }
                Some(changed)
            }
            "InterfacesRemoved" => {
                let (path, removed): (OwnedObjectPath, Vec<&str>) = body.deserialize().ok()?;
                let Some(interfaces) = self.listed.get_mut(path.as_str()) else {
                    return Some(false);
                };
                let before = interfaces.len();
                interfaces.retain(|name, _| !removed.contains(&name.as_str()));
                let changed = interfaces.len() != before;
                if interfaces.is_empty() {
                    self.listed.remove(path.as_str());
                }
                Some(changed)
            }
            "PropertiesChanged" => {
                let (interface, changes, gone): (&str, Properties, Vec<&str>) =
                    body.deserialize().ok()?;
                let used = self.service.properties(interface)?;
                let known = self.listed.get_mut(header.path()?.as_str())?;
                let properties = known.get_mut(interface)?;
                let mut changed = false;
                for (name, value) in changes {
                    if used.contains(&name.as_str()) && properties.get(&name) != Some(&value) {
                        properties.insert(name, value);
                        changed = true;
                    }
                }
                for name in gone {
                    changed |= properties.remove(name).is_some();
                }
                Some(changed)
            }
            _ => None,
        }
    }
}

pub(super) fn property<'a, T>(properties: &'a Properties, name: &str) -> Option<T>
where
    T: TryFrom<&'a OwnedVariant>,
{
    T::try_from(properties.get(name)?).ok()
}
