// src/main.rs     
fn main() {
    let user_status = Status::Inactive;
    user_status.check();
    let user_status = Status::Active(200);
    user_status.check();
}

enum Status {
    Active(i32),
    Inactive,
}
impl Status {
    fn check(&self) {
        match self {
            Status::Active(id) => println!("활성화 상태 (ID: {})", id),
            Status::Inactive => println!("비활성화 상태")
        }
    }
}