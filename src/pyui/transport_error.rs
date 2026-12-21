/// Why a command could not be delivered to `PyUI`.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum TransportError {
    /// Nothing is listening on the message port, so `PyUI` is not running or not hosting.
    #[error("nothing is listening on PyUI message port {port}")]
    NoListener {
        /// The port that was tried.
        port: u16,
    },
    /// The connection was made but reading or writing failed.
    #[error("PyUI socket error: {0}")]
    Io(#[from] std::io::Error),
}
