//! SANAD-DNS Protocol Layer
//!
//! Handles DNS over UDP, TCP, DoH (DNS over HTTPS), DoT (DNS over TLS), and DoQ (DNS over QUIC).

pub mod udp;
pub mod tcp;
pub mod doh;
pub mod dot;
pub mod doq;

pub use udp::UdpListener;
pub use tcp::TcpListener;
pub use doh::DohListener;
pub use dot::DotListener;
pub use doq::DoqListener;
