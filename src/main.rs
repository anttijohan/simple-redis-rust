#![allow(unused_imports)]
use std::net::TcpListener;
use std::net::TcpStream;
use std::io::BufReader;
use std::io::Read;
use std::io::Write;
use std::io::BufRead;


fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    println!("Logs from your program will appear here!");
    
    let listener = TcpListener::bind("127.0.0.1:6379").unwrap();

    
    for stream in listener.incoming() {
        match stream {
            Ok(mut _stream) => {
                // Read the stream
                println!("accepted new connection");

                let mut reader  = BufReader::new(_stream);

                loop {
                    let mut bytes   = vec![0; 256];
                    let     len     = reader.read(&mut bytes).unwrap();
                    
                    if len == 0 {
                        break;
                    }

                    reader.get_mut().write_all(b"+PONG\r\n").unwrap();
                    println!("Sent: PONG");
                }
                
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}