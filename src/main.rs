#![allow(unused_imports)]
use std::net::TcpListener;
use std::net::TcpStream;
use std::io::BufRead;
use std::io::BufReader;
use std::io::Read;
use std::io::Write;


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

  
                    println!("Received line: {}", line?);
                    println!("Sent: PONG");
                    
                    let mut buffer = vec![0; 256];
                    let     len    = reader.read(&mut buffer).unwrap();

                    if len == 0 {
                        println!("Connection closed");
                        break;
                    }

                    let line = std::str::from_utf8(&buffer[..len]).unwrap();
                    
                    println!("Received: {}", line);
                    reader.get_mut().write_all(b"+PONG\r\n").unwrap();

                }
                
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}
