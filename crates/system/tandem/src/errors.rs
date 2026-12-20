use zbus::DBusError;

#[derive(DBusError, Debug)]
#[zbus(prefix = "com.lantharos.Roof.Tandem.Error")]
pub(crate) enum TandemError {
    #[zbus(error)]
    ZBus(zbus::Error),
    Denied(String),
    NotFound(String),
    Busy(String),
    Failed(String),
    InvalidArgs(String),
    TimedOut(String),
}

pub(crate) type Answer<T> = Result<T, TandemError>;

impl From<std::io::Error> for TandemError {
    fn from(error: std::io::Error) -> Self {
        Self::Failed(error.to_string())
    }
}

impl From<zbus::fdo::Error> for TandemError {
    fn from(error: zbus::fdo::Error) -> Self {
        Self::ZBus(error.into())
    }
}
