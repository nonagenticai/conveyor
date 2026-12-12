//! What both images share: configuration, the capability error, and the command line.

pub mod config;
pub mod entry;
pub mod error;
pub mod process;
pub mod runner;

pub use config::Config;
pub use error::CapabilityError;

/// The pod-local marker a paused login writes into the work directory.
///
/// The executor is a capability, not an HTTP client: `Config` carries only the work and out
/// directories, and the job token lives in the runner. So the OTP pause is signalled the only way
/// two processes sharing one `emptyDir` can: the executor creates [`OTP_PENDING_FILE`] when the
/// site's one-time-code challenge appears, and the runner — which holds the token — watches for
/// it, posts `{"capability":"awaiting_otp"}` on the job's progress route and then polls the late
/// `inputs/otp.json` secret into the work directory the executor reads. Nothing about this file
/// is a secret: it carries only the word `awaiting`, and its presence is the whole message.
pub const OTP_PENDING_FILE: &str = "otp.pending";
