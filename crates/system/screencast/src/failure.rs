use zbus::DBusError;

#[derive(Clone, Debug, DBusError)]
#[zbus(prefix = "com.lantharos.Kestrel.Screencast.Error")]
pub(crate) enum Failure {
    #[zbus(error)]
    ZBus(zbus::Error),
    AllPipelinesFailed(String),
    PipelineError(String),
    SaveToDiskDisabled(String),
    AlreadyRecording(String),
    RecorderError(String),
    OutOfDiskSpace(String),
    FileRemoved(String),
    WriteFailed(String),
}

impl Failure {
    pub(crate) fn recorder(message: impl Into<String>) -> Self {
        Self::RecorderError(message.into())
    }
}
