//! In-process MCP. The HTTP gateway is a feature and defaults off.
//! A caller cannot mint a capability. Tools present a token Layer 1 already minted.

mod audit;
mod capability;
mod ffi;
mod http_gateway;
mod server;

pub use audit::AuditLog;
pub use capability::CallerContext;
pub use http_gateway::{start_opt_in_http_gateway, HttpGatewayConfig};
pub use server::{ComputeParams, MainframeMcpServer, QueryStateParams, ScheduleTaskParams};
