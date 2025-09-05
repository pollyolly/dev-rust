enum Message {
    Quit,
    Move {x: i32, y:i32},
    Write(String)
}

fn process_message(msg: Message) {
    match msg {
        Message::Quit => {
            println!("Quit message received");
        }
        Message::Move { x, y } => {
            println!("Move message: x = {}, y = {}", x, y);
        }
        Message::Write(text) => {
            println!("Write message: {}", text);
        }
    }
}
fn main() {
    let message1 = Message::Move { x: 10, y: 20 };
    let message2 = Message::Write(String::from("Hello, world!"));
    process_message(message1);
    process_message(message2);
}
