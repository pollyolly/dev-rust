use std::time::Instant;

fn fib(n: i32) -> i32 {
    if n == 0 || n == 1 {
        return n
    }
    fib(n - 1) + fib(n - 2)
}

fn main(){
    let start = Instant::now();
    for i in 0..42 {
        fib(i);
    }
    let duration = start.elapsed();
    println!("Rust Execution time: {:?}", duration);
    println!("Go Execution time: 3s");
}

