trait MyTrait {
    fn test(&self) -> impl MyTrait;
}

struct MyStructA {
    pub field: String,
}

impl MyTrait for MyStructA {
    fn test(&self) -> impl MyTrait {
        println!("Inside trait test method implementation for MyStructA");
        MyStructA {
            field: "a".to_string(),
        }
    }
}

impl MyStructA {
    pub fn new() -> Self {
        MyStructA {
            field: "new_a".to_string(),
        }
    }
}

struct MyStructB {
    pub field: String,
}

impl MyTrait for MyStructB {
    fn test(&self) -> impl MyTrait {
        println!("Inside trait test method implementation for MyStructB");
        MyStructB {
            field: "b".to_string(),
        }
    }
}

impl MyStructB {
    pub fn new() -> Self {
        MyStructB {
            field: "new_b".to_string(),
        }
    }
}

fn main() {
    let my_struct_a: MyStructA = MyStructA::new();
    println!("my struct a: {}", my_struct_a.field);
    my_struct_a.test();
    println!("my new struct a: {}", my_struct_a.field);

    let my_struct_b: MyStructB = MyStructB::new();
    println!("my struct b: {}", my_struct_b.field);
    my_struct_b.test();
    println!("my new struct b: {}", my_struct_b.field);
}
