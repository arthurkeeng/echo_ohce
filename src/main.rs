use std::{env, io::{ErrorKind, Read, Write}, net::{TcpListener, TcpStream}, thread};




fn handle_client(mut stream : TcpStream){
    let peer_address = stream.peer_addr()
        .map_or_else(|_|"unknown".to_string(), |addr|addr.to_string());

    println!("Handling connection from {}" , peer_address);
    let mut buffer = [0;1024];
    loop {
        match stream.read(&mut buffer){
            Ok(s) => {
                if s == 0{
                    println!("Client closed connection ");
                    break;
                }
                if let Err(e) = stream.write_all(&buffer[0..s]){
                    eprintln!("Write error {}" , e);
                    break;
                }
            },
            Err(e) if e.kind() == ErrorKind::Interrupted => continue, 
            Err(e) => {
                match e.kind() {
                    ErrorKind::ConnectionReset =>{
                        println!("Client {} reset connection ", peer_address)
                    } 
                    _ => { 
                        eprintln!("SomeOther error happened")
                    }
                }
                break;
            }
        }
    }
    println!("Connection finished for : {}" , peer_address )
}

fn main(){
    let addr  = env::args().nth(1).unwrap_or_else(||"127.0.0.1:8080".to_string());

    let listener = TcpListener::bind(&addr).expect("Failed to bind to address");

    println!("Currently listening on port {}" , addr);

    for stream_result in listener.incoming(){
        match stream_result{
            Ok(stream) => {
                thread::spawn(move||{
                    handle_client(stream);

                });
            }
            Err(e) =>{
                eprintln!("Failed to accept connection {}" , e);
            }
        }
    }
     
}