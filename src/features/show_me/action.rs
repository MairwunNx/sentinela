use crate::entities::session::SignedIn;

/// Who is signed in, with the role and the CSRF token the web app sends with each change.
pub struct ShowMe {
    /// Whether a browser can sign in, or only the Mini App.
    browser_sign_in: bool,
}

/// The person and what the web app may offer them.
pub struct Me {
    pub signed_in: SignedIn,
    pub browser_sign_in: bool,
}

impl ShowMe {
    pub fn new(browser_sign_in: bool) -> Self {
        Self { browser_sign_in }
    }

    pub fn run(&self, signed_in: SignedIn) -> Me {
        Me { signed_in, browser_sign_in: self.browser_sign_in }
    }
}
