/// The errors an action may return. The app turns them into HTTP codes.
#[derive(Debug)]
pub enum AppError {
    /// The input breaks a rule. The app answers 400.
    InvalidInput(String),
    /// The request clashes with the current state, such as arming twice. The app answers 409.
    Conflict(String),
    /// The database failed. The app answers 500.
    Db(sqlx::Error),
    /// A service outside the process failed, such as the bucket. The app answers 502.
    Upstream(String),
}

impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        Self::Db(error)
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidInput(message) | Self::Conflict(message) => f.write_str(message),
            Self::Db(error) => write!(f, "the database failed: {error}"),
            Self::Upstream(message) => write!(f, "{message}"),
        }
    }
}
