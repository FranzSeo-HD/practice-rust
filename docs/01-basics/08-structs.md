# 구조체

Java의 `class`는 없고 `struct`(데이터) + `impl`(메서드)로 나눠 쓴다. `interface`는 `trait`, 상속은 없다.

## 정의와 생성

## 메서드(impl)

`&self`는 읽기, `&mut self`는 변경. 생성자 대신 보통 `new` 함수를 만든다.

```rust
struct User {
    name: String,
    age: u32,
}

impl User {
    fn new(name: &str, age: u32) -> Self {
        Self { name: name.to_string(), age }
    }

    fn greet(&self) {
        println!("{} ({})", self.name, self.age);
    }

    fn birthday(&mut self) {
        self.age += 1;
    }
}

fn main() {
    let mut u = User::new("Kim", 20);
    u.birthday();
    u.greet(); // Kim (21)
}
```

## 메모리와 "값 없음"

Rust는 값을 그 자리에 직접 담는 것이 기본이다.

| 코드 | 메모리 |
|---|---|
| `struct Empty;` | 크기 0바이트, 할당 없음 |
| `let a: Option<User> = None;` | `User`가 들어갈 자리를 잡아 두고 None 표시 |
| `let b: Option<Box<User>> = None;` | 포인터 자리만 있고 힙 할당 없음 |
| `let u: User;` | 값을 넣기 전에는 읽을 수 없음 (컴파일 에러) |
