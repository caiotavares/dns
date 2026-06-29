use std::net::SocketAddr;
use std::net::UdpSocket;

const MAX_SIZE: usize = 100;

fn listen() -> (SocketAddr, Vec<u8>) {
    let socket = UdpSocket::bind("127.0.0.1:63").expect("Failed to bind");
    let mut buf = [0; MAX_SIZE];
    let (size, src_addr) = socket.recv_from(&mut buf).expect("Failed to receive data");
    return (src_addr, buf[..size].to_vec());
}

fn main() {
    loop {
        let (src_addr, data) = listen();
        println!("Data received from {}: {:02X?}", src_addr, data);
    }
}
