use anyhow::{Context, Result};
use common::ssdp;
use std::net::{Ipv4Addr, SocketAddrV4};
use std::time::Duration;

/// Discover a LocalUpdater server on the LAN via SSDP.
///
/// Returns the server's HTTP base URL (e.g. `http://192.168.1.50:8080`).
pub async fn discover_server(timeout: Duration) -> Result<String> {
    let multicast_addr: Ipv4Addr = ssdp::SSDP_MULTICAST_ADDR.parse()?;
    let ssdp_target = SocketAddrV4::new(multicast_addr, ssdp::SSDP_PORT);

    // Create a UDP socket using socket2 for proper configuration
    let socket = socket2::Socket::new(
        socket2::Domain::IPV4,
        socket2::Type::DGRAM,
        Some(socket2::Protocol::UDP),
    )?;
    socket.set_nonblocking(true)?;
    // Bind to ephemeral port
    let bind_addr = SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 0);
    socket.bind(&socket2::SockAddr::from(bind_addr))?;

    // Convert to tokio UdpSocket
    let std_socket: std::net::UdpSocket = socket.into();
    let udp = tokio::net::UdpSocket::from_std(std_socket)?;

    // Send M-SEARCH
    let request = ssdp::build_msearch_request();
    udp.send_to(&request, ssdp_target).await.context("Failed to send M-SEARCH")?;

    println!("[SSDP] M-SEARCH sent, waiting for response...");

    // Wait for response with timeout
    let mut buf = [0u8; 2048];
    let result = tokio::time::timeout(timeout, udp.recv_from(&mut buf)).await;

    match result {
        Ok(Ok((n, src))) => {
            let data = &buf[..n];
            match ssdp::parse_msearch_response(data) {
                Some(location) => {
                    println!("[SSDP] Discovered server at {location} (from {src})");
                    Ok(location)
                }
                None => anyhow::bail!("Received invalid SSDP response from {src}"),
            }
        }
        Ok(Err(e)) => Err(e).context("Failed to receive SSDP response"),
        Err(_) => anyhow::bail!("SSDP discovery timed out after {}s", timeout.as_secs()),
    }
}
