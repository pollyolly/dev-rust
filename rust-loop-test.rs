use std::time::Instant;
fn main(){
    let start = Instant::now();
    let mut k = 0;
    for i in 0..1000000000000i64 {
        k += i;
    }
    let duration = start.elapsed();
    println!("Total:{:?}",k);
    println!("Rust Loop Execution time: {:?}", duration);
}
