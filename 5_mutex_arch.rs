use std::thread;
use std::sync::Arc;
fn main(){
    let data = Arc::new(5);
    let data_clone = Arc::clone(&data);
    //let data_clone = 5; //Test Only
    let handle = thread::spawn(move || {
        println!("Thread: {:?}", *data_clone);
    });
    handle.join().unwrap();
}
