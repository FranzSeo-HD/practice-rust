// src/main.rs
mod field_struct;            
use field_struct::User;
fn main() {
    let u = User { username: String::from("kim"), email: String::from("kim@gmail.com"), active: true };
    println!("{} {}", u.username, u.email);
}
