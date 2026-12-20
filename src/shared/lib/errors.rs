use super::text::Text;

/// The errors an action may return. The app turns them into HTTP codes.
#[derive(Debug)]
pub enum AppError {
    /// The input breaks a rule. The app answers 400.
    InvalidInput(String),
    /// No sign-in, or one that ended. The app answers 401.
    Unauthorized(String),
    /// Signed in, but the role doesn't allow it. The app answers 403.
    Forbidden(String),
    /// No such thing, such as a camera nobody listed. The app answers 404.
    NotFound(String),
    /// The request clashes with the current state. The app answers 409.
    Conflict(String),
    /// A refusal a person reads, such as arming twice, in every language: a channel answers in the sender's own,
    /// HTTP in English. The app answers 409.
    Refused(Text),
    /// Input a person sent that breaks a rule, such as a pause too long, in every language. The app answers 400.
    Rejected(Text),
    /// The database failed. The app answers 500.
    Db(sqlx::Error),
    /// A service outside the process failed, such as the bucket. The app answers 502.
    Upstream(String),
    /// A device a person waits on didn't answer or refused, such as a camera that turns: the message says which and
    /// why. The app answers 503 with it.
    Unavailable(String),
}

impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        Self::Db(error)
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidInput(message)
            | Self::Unauthorized(message)
            | Self::Forbidden(message)
            | Self::NotFound(message)
            | Self::Conflict(message) => f.write_str(message),
            Self::Refused(text) | Self::Rejected(text) => f.write_str(&text.en),
            Self::Db(error) => write!(f, "the database failed: {error}"),
            Self::Upstream(message) | Self::Unavailable(message) => write!(f, "{message}"),
        }
    }
}
