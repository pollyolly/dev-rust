//Include rust file from different directory
#[path = "./test_dir/test1.rs"] mod test1;
//mod test1;
mod test3;

fn main(){
    let mut counter = Counter::new();
    counter.increment().increment().increment().decrement();
    println!("Counter: {}", counter.get());
    print_function();
    let result_ok: Result<i32,()> = Ok(10);
    let unwrapped_ok = result_ok.unwrap();
    println!("{}", unwrapped_ok);
    println!("{}", test_result().unwrap());
}
fn test_result() -> Result<i32, ()>{
    Ok(43)
}
fn print_function(){
    test1::function_testone();
    test3::test_function_three();
    create_collection();
}
fn create_collection(){
    let test_vec = vec!["one", "two", "three", "four", "five"];
    let mut new_vec = Vec::new();
    let mut counter = 1;
    let mut counter2 = 0;
    loop {
         println!("{}", test_vec[counter2]);
         counter2 += 1;
         if counter2 == 5 { //End the loop when reach to five 
                            //Prevent out of index from infinite loop
            break;
         }
    }
    while counter < 11 {
        new_vec.push(counter);
        counter += 1;
    }
    println!("{:?}", new_vec);
    //char = '' Single quote for single character.
    //&str = " " for double quote. 
            //Define string literals. 
            //String in rust. 
            //Double quote for sequence of character.
    let chain_vec = test_vec.into_iter().skip(2).take(3).collect::<Vec<&str>>();
    println!("{:?}",chain_vec);
}

struct Counter {
    count: i32,
}

impl Counter {
    fn new() -> Self {
        Counter { count: 0 }
    }
    fn increment(&mut self) -> &mut Self {
        self.count += 1;
        self
    }
    fn decrement(&mut self) -> &mut Self {
        self.count -= 1;
        self
    }
    fn get(&self) -> i32 {
        self.count
    }
}
