//! Who is calling. The set of scopes is not stored here.
//! `Kernel::has_scope` is the check, against the token minted at boot.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallerOrigin {
    Layer1Internal,
    Layer2MojoOperator,
    Layer3Bridge,
    Layer5Ui,
    Layer6Adapter,
    Host,
}

impl CallerOrigin {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Layer1Internal => "layer1_internal",
            Self::Layer2MojoOperator => "operator",
            Self::Layer3Bridge => "bridge",
            Self::Layer5Ui => "ui",
            Self::Layer6Adapter => "adapter",
            Self::Host => "host",
        }
    }

    pub fn is_inner(self) -> bool {
        matches!(self, Self::Layer1Internal | Self::Layer2MojoOperator)
    }
}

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
        Self::bind(session_id, CallerOrigin::Layer3Bridge.as_str(), read_token)
    }
}
