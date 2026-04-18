#![allow(unused_imports)]
//use std::net::TcpListener;
//use std::net::TcpStream;
use tokio::net::{
    TcpListener,
    TcpStream
};
use tokio::io::{
    AsyncBufRead,
    BufReader
};
//use std::io::BufRead;
//use std::io::BufReader;
use std::io::Read;
use std::io::Write;


#[tokio::main]
async fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    println!("Logs from your program will appear here!");
    
    let listener = TcpListener::bind("127.0.0.1:6379").await.unwrap();

    
    loop {

        let stream = listener.accept().await;

        match stream {
            Ok(mut _stream) => {
                // Read the stream
                println!("accepted new connection");

                tokio::spawn(async move {

                    let mut reader = BufReader::new(_stream);
                    let mut buffer = [0; 1024];
                    loop {
                        
                        let message_length = reader.read(&mut buffer).await.unwrap();
                        
                        if message_length == 0 {
                            println!("Connection closed");
                            break;
                        }
                        
                        let line = std::str::from_utf8(&buffer[..message_length]).unwrap();
                        
                        println!("Received: {}", line);
                        reader.get_mut().write_all(b"+PONG\r\n").await.unwrap();
                        
                        println!("Sent: PONG");
                    }
                });
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }

    }

}
