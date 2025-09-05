pub fn main(){
    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 10 {
            break counter;
        }
    };
    println!("{}", result);

    'outer: loop {
        test_print("Outer Loop");
        //break 'outer;
        'inner: loop {
            test_print("Inner Loop");
            //break 'inner;
            break 'outer;
        }
    };
}

pub fn test_print(test: &str){
    println!("{}", test);
}
pub fn function_testone(){
    println!("Test one function");
}
