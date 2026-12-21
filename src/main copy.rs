// struct User {
//     name: String,
//     age: u32,
//     active: bool,
// }


// impl User {
//     fn new(name: &str, age: u32) -> Self {
//         User {name: name.to_string(), age, active:true}
//     }

//     fn greet(&self) -> String {
//         format!("Hi I'm {}!", self.name)
//     }

//     fn deactivate(&mut self) {
//         self.active = false;
//     }
// }



// fn main() {
//     let user = User {
//         name: String::from("Alice"),
//         age: 30,
//         active: true,
//     };
//     println!("{}", user.greet());

//     let mut u = User::new("Bob", 25);
//     println!("{}", u.greet());

//     u.deactivate();
//     println!("active: {}, age: {}", u.active, u.age);

//     let total = add(23, 13);
//     println!("{}", total);
//     println!("Hello, world!");
// }

// fn add(a:i32, b:i32) -> i32 {
//     // let total = a+b;
//     // println!("{}", total);
//     a+b
// }




// use std::env;

// fn main(){
//     let args: Vec<String> = env::args().collect();

//     if args.len() < 2 {
//         eprintln!("用法： cargo run -- <任务内容>");
//         return;   
//     }

//     let task = &args[1];
//     println!("✅ 已添加任务: {}", task);
// }