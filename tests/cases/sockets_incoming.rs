use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

fn main() {
    let listener = TcpListener::bind(("127.0.0.1", 0u16)).unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = std::thread::spawn(move || {
        for (i, stream) in listener.incoming().enumerate() {
            let mut stream = stream.unwrap();
            let mut byte = [0u8; 1];
            stream.read_exact(&mut byte).unwrap();
            stream.write_all(&[byte[0] + 1]).unwrap();
            if i == 1 {
                break;
            }
        }
    });
    let host = "127.0.0.1";
    for n in [3u8, 7] {
        let mut s = TcpStream::connect((host, port)).unwrap();
        s.write_all(&[n]).unwrap();
        let mut back = [0u8; 1];
        s.read_exact(&mut back).unwrap();
        println!("{}", back[0]);
    }
    server.join().unwrap();
}
