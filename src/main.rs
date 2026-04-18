use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;

fn main() {
    println!("Logs from your program will appear here!");
    
    let listener = TcpListener::bind("127.0.0.1:6379").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                println!("accepted new connection");

                let mut reader = BufReader::new(stream);

                loop {
                    let mut bytes = vec![0; 512];
                    match reader.read(&mut bytes) {
                        Ok(0) => break,
                        Ok(_) => {
                            reader.get_mut().write_all(b"+PONG\r\n").unwrap();
                            println!("Sent: PONG");
                        }
                        Err(_) => break,
                    }
                }
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}