use common::ssdp;
use std::net::{Ipv4Addr, SocketAddrV4, UdpSocket};

pub fn start_ssdp_responder(http_port: u16) {
    std::thread::spawn(move || {
        if let Err(e) = run_ssdp_loop(http_port) {
            eprintln!("[SSDP] Responder error: {e}");
        }
    });
}

fn run_ssdp_loop(http_port: u16) -> anyhow::Result<()> {
    let multicast_addr: Ipv4Addr = ssdp::SSDP_MULTICAST_ADDR.parse()?;

    // Use socket2 for multicast configuration
    let socket = socket2::Socket::new(
        socket2::Domain::IPV4,
        socket2::Type::DGRAM,
        Some(socket2::Protocol::UDP),
    )?;

    socket.set_reuse_address(true)?;

    // Bind to SSDP port
    let bind_addr = SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, ssdp::SSDP_PORT);
    socket.bind(&socket2::SockAddr::from(bind_addr))?;

    // Join multicast group on all interfaces
    socket.join_multicast_v4(&multicast_addr, &Ipv4Addr::UNSPECIFIED)?;

    let udp: UdpSocket = socket.into();
    let mut buf = [0u8; 2048];

    // Determine local IP for LOCATION header
    let local_ip = local_ip_address::local_ip()
        .map(|ip| ip.to_string())
        .unwrap_or_else(|_| "127.0.0.1".to_string());

    let location = format!("http://{}:{}", local_ip, http_port);
    println!("[SSDP] Responder started, advertising LOCATION: {location}");

    loop {
        let (n, src) = match udp.recv_from(&mut buf) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("[SSDP] recv_from error: {e}");
                continue;
            }
        };

        if ssdp::is_valid_msearch(&buf[..n]) {
            let response = ssdp::build_msearch_response(&location);
            if let Err(e) = udp.send_to(&response, src) {
                eprintln!("[SSDP] Failed to send response to {src}: {e}");
            } else {
                println!("[SSDP] Responded to M-SEARCH from {src}");
            }
        }
    }
}
