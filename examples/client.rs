use std::io::{Read, Write};
use std::net::TcpStream;

fn main() -> std::io::Result<()> {
    let addr = std::env::args().nth(1).unwrap_or_else(|| "127.0.0.1:7001".into());
    let mut stream = TcpStream::connect(addr)?;
    stream.write_all(&[0x01])?; // +1 (1 byte)
    let mut add = [0u8; 9];
    add[0] = 0x02;
    add[1..9].copy_from_slice(&42u64.to_le_bytes());
    stream.write_all(&add)?;    // +42 (9 bytes)
    stream.write_all(&[0x00])?; // read total (1 byte)
    let mut resp = [0u8; 8];
    stream.read_exact(&mut resp)?;
    println!("Cluster count: {}", u64::from_le_bytes(resp));
    Ok(())
}
