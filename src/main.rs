#![allow(unused_imports)]
use std::net::TcpListener;
use std::net::TcpStream;
use std::io::BufReader;
use std::io::Write;
use std::io::Read;


fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    println!("Logs from your program will appear here!");
    
    let listener = TcpListener::bind("127.0.0.1:6379").unwrap();

    
    for stream in listener.incoming() {
        match stream {
            Ok(mut _stream) => {
                // Read the stream
                println!("accepted new connection");

                let mut reader  = BufReader::new(&mut _stream);
                let mut bytes   = vec![0; 256];
                let     len     = reader.read(&mut bytes).unwrap();
                let     line    = std::str::from_utf8(&bytes[..len]);

                match line {

                    Ok("PING") => {
                        _stream.write_all(b"+PONG\r\n").unwrap();
                        println!("Sent: PONG");
                    }

                    _ => {
                        println!("No answer");
                    }

                }

                println!("Received: {}", line.unwrap());
                
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}