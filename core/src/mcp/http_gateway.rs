//! Layer 4 HTTP gateway. Off unless the process sets `enabled` and the
//! crate is built with `--features http-gateway`.

use std::sync::{Arc, Mutex};

use crate::kernel::Kernel;

#[derive(Debug, Clone)]
pub struct HttpGatewayConfig {
    pub enabled: bool,
    pub bind_addr: String,
}

impl Default for HttpGatewayConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            bind_addr: "127.0.0.1:8787".to_string(),
        }
    }
}

pub fn start_opt_in_http_gateway(
    config: &HttpGatewayConfig,
    kernel: Arc<Mutex<Kernel>>,
    read_token: &str,
) -> Result<(), String> {
    if !config.enabled {
        return Err("Layer 4 HTTP MCP gateway is disabled (enabled = false).".into());
    }
    #[cfg(not(feature = "http-gateway"))]
    {
        let _ = (kernel, read_token);
        Err("http-gateway feature is not compiled in. The socket stays closed.".into())
    }
    #[cfg(feature = "http-gateway")]
    {
        bind_gateway(config, kernel, read_token)
    }
}

#[cfg(feature = "http-gateway")]
fn bind_gateway(
    config: &HttpGatewayConfig,
    kernel: Arc<Mutex<Kernel>>,
    read_token: &str,
) -> Result<(), String> {
    use crate::mcp::audit::AuditLog;
    use crate::mcp::capability::CallerContext;
    use crate::mcp::server::MainframeMcpServer;
    use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
    use rmcp::transport::streamable_http_server::tower::{
        StreamableHttpServerConfig, StreamableHttpService,
    };
    use std::sync::Arc as StdArc;

    let token = read_token.to_string();
    let audit = StdArc::new(AuditLog::default());
    let service = StreamableHttpService::new(
        move || {
            let caller = CallerContext::restricted_http("http-gateway", token.clone());
            Ok(MainframeMcpServer::bind(
                StdArc::clone(&kernel),
                caller,
                StdArc::clone(&audit),
            ))
        },
        StdArc::new(LocalSessionManager::default()),
        StreamableHttpServerConfig::default(),
    );
    let app = axum::Router::new().nest_service("/mcp", service);
    let runtime = tokio::runtime::Runtime::new().map_err(|err| err.to_string())?;
    runtime.block_on(async move {
        let listener = tokio::net::TcpListener::bind(&config.bind_addr)
            .await
            .map_err(|err| format!("bind {}: {err}", config.bind_addr))?;
        axum::serve(listener, app)
            .await
            .map_err(|err| format!("http gateway: {err}"))
    })
}
