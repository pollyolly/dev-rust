#[warn(unused_parens)]
fn main(){
//===== Match
    let e = "e";
    let p = "k";
    match e {
        "e"=>println!("Letter e"),
        "p"=>println!("Letter p"),
        _=>println!("Something else")
    }
//===== If else
    if p=="k" {
        println!("Letter p");
    } else {
        println!("No letter");
    }
//===== For Loop
let t = vec![1,2,3,4,5,6,7,8,9,10];
    for x in t {
        if x % 2 == 0 {
            println!("Even: {}", x);
        }
        else {
            println!("Odd: {}", x);
        }
    }
    for p in (0..10).step_by(2) {
        println!("val: {p}"); //print by 2
    }
}
