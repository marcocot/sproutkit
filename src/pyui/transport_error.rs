/// Why a command could not be delivered to `PyUI`.
#[cfg_attr(docsrs, doc(cfg(target_os = "linux")))]
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum TransportError {
    /// Nothing is listening on the message port, so `PyUI` is not running or not hosting.
    #[error("nothing is listening on PyUI message port {port}")]
    NoListener {
        /// The port that was tried.
        port: u16,
    },
    /// `PyUI` did not take the command within the send timeout, usually
    /// because it is busy drawing. The command was dropped.
    #[error("PyUI did not take the command in time")]
    TimedOut,
    /// Connecting or writing failed for another reason.
    #[error("PyUI socket error: {0}")]
    Io(#[from] std::io::Error),
}
