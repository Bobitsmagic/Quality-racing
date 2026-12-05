use std::{
    io::{self, Error, Read, Write},
    net::{SocketAddr, TcpStream, UdpSocket},
    time::{Duration, Instant},
};

use super::packages::package::{self, Package, PackageType};

pub const SERVER_PORT: u16 = 7214;
pub const CLIENT_PORT_START: u16 = 7215;
pub const SERVER_ADDR: &str = "puktuck.com";
pub const ZERO_ADDR: &str = "0.0.0.0";

pub const UDP_TIMEOUT: Duration = Duration::from_millis(1);
pub const TCP_TIMEOUT: Duration = Duration::from_millis(1000);

pub fn send_package_tcp(package: impl Package, stream: &mut TcpStream) -> Result<(), Error> {
    let pt = package.make_package_type();
    let data = pt.to_bytes();

    // println!("Sending: {:?}", data);

    return stream.write_all(&data);
}

pub fn send_package_type_tcp(pt: PackageType, stream: &mut TcpStream) {
    let data = pt.to_bytes();

    // println!("Sending: {:?}", data);

    if data.len() == 0 {
        println!("Oh no this should not happen");
    }

    stream
        .write_all(&data)
        .expect(&format!("Failed to send package {:?}", pt));
}

pub fn receive_package_tcp(stream: &mut TcpStream) -> io::Result<PackageType> {
    let mut data = [0; package::MAX_PACKAGE_SIZE];

    let res = stream.read(&mut data);

    return match res {
        Ok(size) => Ok(PackageType::from_bytes(&data[..size])),
        Err(error) => Err(error),
    };
}

pub fn collect_udp_packages(
    socket: &UdpSocket,
    max_duration: Duration,
) -> Vec<(PackageType, SocketAddr)> {
    let mut packages = Vec::new();

    let start_time = std::time::Instant::now();
    let mut data = [0; package::MAX_PACKAGE_SIZE];

    while start_time.elapsed() < max_duration {
        match socket.recv_from(&mut data) {
            Ok((size, addr)) => {
                let pt = PackageType::from_bytes(&data[..size]);
                packages.push((pt, addr));
            }
            Err(error) => {
                if error.kind() != std::io::ErrorKind::TimedOut
                    && error.kind() != std::io::ErrorKind::WouldBlock
                {
                    panic!("Failed to collect udp package: {:?}", error);
                }
            }
        }
    }

    return packages;
}

pub fn collect_udp_packages_timed(
    socket: &UdpSocket,
    max_duration: Duration,
    time_stamp: &Instant,
) -> Vec<(PackageType, f64)> {
    let mut packages = Vec::new();

    let start_time = std::time::Instant::now();
    let mut data = [0; package::MAX_PACKAGE_SIZE];

    while start_time.elapsed() < max_duration {
        match socket.recv_from(&mut data) {
            Ok((size, _)) => {
                let pt = PackageType::from_bytes(&data[..size]);
                packages.push((pt, time_stamp.elapsed().as_secs_f64()));
            }
            Err(error) => {
                if error.kind() != std::io::ErrorKind::TimedOut
                    && error.kind() != std::io::ErrorKind::WouldBlock
                {
                    panic!("Failed to collect udp package: {:?}", error);
                }
            }
        }
    }

    return packages;
}

pub fn find_udp_package(socket: &UdpSocket, max_duration: Duration) -> Option<PackageType> {
    let start_time = std::time::Instant::now();
    let mut data = [0; package::MAX_PACKAGE_SIZE];

    while start_time.elapsed() < max_duration {
        match socket.recv_from(&mut data) {
            Ok((size, _)) => {
                let pt = PackageType::from_bytes(&data[..size]);
                return Some(pt);
            }
            Err(error) => {
                if error.kind() != std::io::ErrorKind::TimedOut
                    && error.kind() != std::io::ErrorKind::WouldBlock
                {
                    panic!("Failed to collect udp package: {:?}", error);
                }
            }
        }
    }

    return None;
}

pub fn find_udp_package_socket(
    socket: &UdpSocket,
    max_duration: Duration,
) -> Option<(PackageType, SocketAddr)> {
    let mut data = [0; package::MAX_PACKAGE_SIZE];

    let prev_timeout = socket.read_timeout().expect("Could not retrive timeout");
    socket.set_read_timeout(Some(max_duration)).unwrap();

    let ret = match socket.recv_from(&mut data) {
        Ok((size, addr)) => {
            let pt = PackageType::from_bytes(&data[..size]);
            Some((pt, addr))
        }
        Err(error) => {
            if error.kind() != std::io::ErrorKind::TimedOut
                && error.kind() != std::io::ErrorKind::WouldBlock
            {
                panic!("Failed to collect udp package: {:?}", error);
            } else {
                None
            }
        }
    };

    socket.set_read_timeout(prev_timeout).unwrap();

    return ret;
}

pub fn send_package_udp_to(package: impl Package, socket: &UdpSocket, addr: SocketAddr) {
    let pt = package.make_package_type();
    let data = pt.to_bytes();

    socket
        .send_to(&data, addr)
        .expect(&format!("Failed to send package to {:?}", pt));
}

pub fn broad_cast_udp(package: impl Package, socket: &UdpSocket, addrs: &[SocketAddr]) {
    let pt = package.make_package_type();
    let data = pt.to_bytes();

    for addr in addrs {
        socket
            .send_to(&data, addr)
            .expect(&format!("Failed to broadcast package to {:?}", addr));
    }
}

pub fn send_package_udp(package: impl Package, socket: &UdpSocket) {
    let pt = package.make_package_type();
    let data = pt.to_bytes();

    socket
        .send(&data)
        .expect(&format!("Failed to send udp package {:?}", pt));
}

pub mod local_udp_handler {
    use std::net::{SocketAddr, UdpSocket};

    pub fn send_byte(socket: &UdpSocket, src: &SocketAddr, byte: u8) {
        socket.send_to(&[byte], src).unwrap();
    }

    pub fn read_byte(socket: &UdpSocket) -> (u8, SocketAddr) {
        let mut buf = [0; 1];
        let (amt, src) = socket.recv_from(&mut buf).unwrap();
        assert_eq!(amt, 1);
        (buf[0], src)
    }

    pub fn read_float(socket: &UdpSocket) -> (f64, SocketAddr) {
        let mut buf = [0; 8];
        let (amt, src) = socket.recv_from(&mut buf).unwrap();

        assert_eq!(amt, 8, "Did not receive 8 bytes to read float64");

        (f64::from_be_bytes(buf), src)
    }

    pub fn read_floats(socket: &UdpSocket) -> (Vec<f64>, SocketAddr) {
        let mut buf = [0; 256];
        let (amt, src) = socket.recv_from(&mut buf).unwrap();

        assert_eq!(amt % 8, 0, "Byte count is not divisible by 8 for float64: {}", amt);
        assert!(amt > 0);

        let float_count = amt / 8;
        let mut ret = Vec::with_capacity(float_count);

        for i in 0..float_count {
            ret.push(f64::from_be_bytes(
                buf[i * 8..i * 8 + 8].try_into().unwrap(),
            ))
        }

        if ret.iter().any(|f| f.is_nan() || f.is_infinite()) {
            panic!("Found NaN or inf values in floats from udp package:\n {:?}", ret);
        }

        (ret, src)
    }

    pub fn send_floats(socket: &UdpSocket, src: &SocketAddr, floats: &[f64]) {
        let mut buf = Vec::new();
        //fill buffer with floats
        for float in floats {
            buf.extend_from_slice(&float.to_be_bytes());
        }

        socket.send_to(&buf, src).unwrap();
    }

    pub fn send_bytes(socket: &UdpSocket, src: &SocketAddr, bytes: &[u8]) {
        socket.send_to(bytes, src).unwrap();
    }
}
