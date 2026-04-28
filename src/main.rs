mod commands;

#[allow(unused_imports)]
pub use crate::commands::bulk_string;
//use std::net::TcpListener;
//use std::net::TcpStream;
use tokio::net::{
    TcpListener,
    TcpStream
};
use tokio::io::{
    AsyncBufRead,
    AsyncReadExt,
    AsyncWriteExt,
    BufReader,
};
use crate::commands::parser;
use crate::commands::parser::RespBufferSplit;

#[tokio::main]
async fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    println!("Logs from your program will appear here!");
    
    let listener = TcpListener::bind("127.0.0.1:6379").await.unwrap();

    
    loop {

        match listener.accept().await {
            Ok((socket, _)) => {
                // Read the stream
                println!("accepted new connection");

                tokio::spawn(async move {

                    let mut reader = BufReader::new(socket);
                    let mut buffer = [0; 1024];
                    loop {
                        
                        let message_length = (&mut reader).read(&mut buffer)
                            .await
                            .unwrap();
                        
                        if message_length == 0 {
                            println!("Connection closed");
                            break;
                        }

                        let (_, resp_buffer_split) = parser::parse(&buffer[..message_length], 0).unwrap();

                        match resp_buffer_split {
                            RespBufferSplit::Array(contents) => {
                                match contents[0] {
                                    RespBufferSplit::BulkString(command_str) => {
                                        match command_str {
                                            "ECHO" =>{
                                                println!("Received: ECHO");
                                                if let RespBufferSplit::BulkString(echo_value) = contents[1] {
                                                    let echo_value_length = echo_value.len();
                                                    // Create byte slice
                                                    let bulk_string_header = [b'$', b'0' + echo_value_length as u8, b'\r', b'\n'];
                                                    let bulk_string_footer = [b'\r', b'\n'];

                                                    // Get mutable reference to the TcpStream
                                                    let mutable_tcp_stream = reader.get_mut();

                                                    // Write the bulk string to the socket
                                                    mutable_tcp_stream.write(&bulk_string_header).await.unwrap();
                                                    mutable_tcp_stream.write(echo_value.as_bytes()).await.unwrap();
                                                    mutable_tcp_stream.write(&bulk_string_footer).await.unwrap();
                                                    mutable_tcp_stream.flush().await.unwrap();

                                                }
                                            },
                                            "PING" => {
                                                println!("Received: PING");
                                                reader.get_mut().write_all(b"+PONG\r\n").await.unwrap();
                                            },
                                            _ => println!("Unsupported command {}", command_str),
                                        }
                                    },
                                    _ => println!("Unsupported array content type"),
                                }
                            }
                            _ => println!("Unsupported response type"),
                        }
                        //let line = std::str::from_utf8(&buffer[..message_length]).unwrap();
                        
                        /*println!("Received: {}", line);
                        reader.get_mut().write_all(b"+PONG\r\n").await.unwrap();
                        
                        println!("Sent: PONG");*/
                    }
                });
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }

    }

}


