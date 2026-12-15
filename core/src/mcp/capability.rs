//! Who is calling. The set of scopes is not stored here.
//! `Kernel::has_scope` is the check, against the token minted at boot.

#[derive(Clone, Debug)]
pub struct CallerContext {
    pub session_id: String,
    pub origin: &'static str,
    pub token: String,
}

impl CallerContext {
    pub fn bind(
        session_id: impl Into<String>,
        origin: &'static str,
        token: impl Into<String>,
    ) -> Self {
        Self {
            session_id: session_id.into(),
            origin,
            token: token.into(),
        }
    }

    /// HTTP callers get the bridge token, which is read-only.
    /// They do not receive a wider set than that token.
    pub fn restricted_http(session_id: impl Into<String>, read_token: impl Into<String>) -> Self {
        Self::bind(session_id, "layer4_http_gateway", read_token)
    }
}
