use std::net::TcpListener;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:8080")
        .expect("Failed to bind to address");

    println!("Server listening on port 8080");

    for stream in listener.incoming() {
        match stream {
            Ok(_stream) => {
                println!("Client connected!");
            }
            Err(error) => {
                println!("Connection failed: {}", error);
            }
        }
    }
}