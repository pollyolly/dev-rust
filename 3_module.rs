
mod my_module;
use my_module::{MyStruct, MyTrait, MyEnum};
//use my_module::{MyTrait};

fn main() {
    let my_struct = MyStruct { field: 10 };
    let resa = MyEnum::VariantA {x:4, y:5};
    my_struct.my_method();
    println!("{:?}", resa);
    my_module::MyFunction();
    println!("Max score: {}", my_module::MAX_SCORE);
}
