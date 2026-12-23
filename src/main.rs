use std::io;
use std::net::SocketAddr;
use std::net::UdpSocket;
use std::time::Duration;

const MAX_SIZE: usize = 100;

fn listen() -> (SocketAddr, Vec<u8>) {
    let socket = UdpSocket::bind("127.0.0.1:63").expect("Failed to bind");
    let mut buf = [0; MAX_SIZE];
    let (size, src_addr) = socket.recv_from(&mut buf).expect("Failed to receive data");
    return (src_addr, buf[..size].to_vec());
}

fn lookup(request: Vec<u8>) -> Result<Vec<u8>, io::Error> {
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.set_read_timeout(Some(Duration::from_secs(3)))?;
    socket.connect("8.8.8.8:53")?;
    socket.send(request.as_slice())?;
    let mut buf = [0u8; 512];
    let len = socket.recv(&mut buf)?;
    Ok(buf[..len].to_vec())
}

fn main() {
    loop {
        let (src_addr, data) = listen();
        println!("Request received from {}: {:02X?}", src_addr, data);
        let response = lookup(data).expect("error reading response");
        println!("Response received: {:02X?}", response);
    }
}
