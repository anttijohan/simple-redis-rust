use tokio::net::{
    TcpListener,
    TcpStream
};
use tokio::io::{
    AsyncReadExt,
    AsyncWriteExt
};

#[tokio::main]
async fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    println!("Logs from your program will appear here!");
    
    let listener = TcpListener::bind("127.0.0.1:6379").await.unwrap();

    
    loop {

        let stream = listener.accept().await;

        match stream {
            Ok((mut stream, _addr)) => {
                // Read the stream
                println!("accepted new connection");

                tokio::spawn(async move {
                    let mut buffer = [0; 1024];
                    loop {
                        
                        let message_length = stream.read(&mut buffer).await.unwrap();
                        
                        if message_length == 0 {
                            println!("Connection closed");
                            break;
                        }
                        
                        let line = std::str::from_utf8(&buffer[..message_length]).unwrap();
                        
                        println!("Received: {}", line);
                        stream.write_all(b"+PONG\r\n").await.unwrap();
                        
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