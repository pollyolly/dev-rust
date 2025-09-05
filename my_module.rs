//mod my_module {
    pub const MAX_SCORE: i32 = 90;
    #[derive(Debug)]
    pub enum MyEnum {
        VariantA{x: i32, y: i32},
        VariantB(String)
    }
    pub struct MyStruct {
        pub field: i32
    }

    pub trait MyTrait {
        fn my_method(&self);
    }

    impl MyTrait for MyStruct {
        fn my_method(&self) {
            println!("MyStruct's method: {}", self.field);
        }
    }
    pub fn MyFunction(){
      println!("This is my function.");
    }
//}
