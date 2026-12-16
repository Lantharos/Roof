use zbus::DBusError;

#[derive(DBusError, Debug)]
#[zbus(prefix = "com.lantharos.Roof.Peek.Error")]
pub(crate) enum PeekError {
    #[zbus(error)]
    ZBus(zbus::Error),
    Denied(String),
    NotFound(String),
    Busy(String),
    Failed(String),
    InvalidArgs(String),
    TimedOut(String),
}

pub(crate) type Answer<T> = Result<T, PeekError>;

impl From<std::io::Error> for PeekError {
    fn from(error: std::io::Error) -> Self {
        Self::Failed(error.to_string())
    }
}

impl From<zbus::fdo::Error> for PeekError {
    fn from(error: zbus::fdo::Error) -> Self {
        Self::ZBus(error.into())
    }
}
