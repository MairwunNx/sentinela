//! Sign-in sessions of the web app: who signed in, with which role, until when. The browser holds a random token,
//! the table only its SHA-256, so a copy of the database opens no session.

mod dal;
mod lib;
mod model;

pub use dal::{delete, read};
pub use lib::access::{require_admin, role_of, user_of};
pub use lib::open::{Opened, open};
pub use lib::queries::delete_expired;
pub use model::{MIGRATIONS, Role, SignedIn};
