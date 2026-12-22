use std::env;

fn main(){
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("用法： cargo run -- <任务内容>");
        return;   
    }

    let task = &args[1];
    println!("✅ 已添加任务: {}", task);
}