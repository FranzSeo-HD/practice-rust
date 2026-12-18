# 모듈

## mod, pub, use

파일 하나가 module 하나다. `mod`로 포함하고 `use`로 가져온다. 기본은 private이며 밖에서 쓰려면 `pub`을 붙인다.

`src/data.rs`

```rust
pub struct Data(pub String);

impl Drop for Data {
    fn drop(&mut self) {
        println!("해제: {}", self.0);
    }
}
```

`src/main.rs`

```rust
mod data;                  // data.rs를 module로 포함
use data::Data;

fn main() {
    {
        let _a = Data(String::from("a"));
        println!("블록 안");
    }                      // 해제: a
    println!("끝");
}
```

출력: `블록 안` → `해제: a` → `끝`

타입이 어느 파일에 정의되어 있든 해제 시점은 **값을 가진 owner의 scope**로 정해진다.

| Java | Rust |
|---|---|
| `import` | `use` |
| `public` | `pub` |
| 파일 이름으로 class를 자동 인식 | `mod data;`로 직접 선언해야 함 |

## private과 pub

기본은 모두 private이다. private 항목은 정의한 module(와 그 하위 module) 안에서만 접근할 수 있다. `struct`, field, function에 `pub`을 각각 붙인다.

`src/user.rs`

```rust
pub struct User {
    pub name: String,      // 어디서나 읽기, 쓰기
    password: String,      // 이 module 안에서만
}

impl User {
    pub fn new(name: &str, password: &str) -> User {
        User {
            name: name.to_string(),
            password: password.to_string(),
        }
    }

    pub fn check(&self, input: &str) -> bool {
        self.password == input
    }
}
```

`src/main.rs`

```rust
mod user;
use user::User;

fn main() {
    let u = User::new("kim", "1234");
    println!("{} {}", u.name, u.check("1234"));  // kim true
    // println!("{}", u.password);               // 에러 E0616
}
```

- private field가 하나라도 있으면 다른 module에서 `User { ... }`로 직접 만들 수 없다. `pub fn new`를 제공한다.
- `enum`은 `pub`을 붙이면 모든 variant가 공개된다.
- private의 기준은 `struct`가 아니라 **module**이다. 같은 파일 안의 코드는 private field에 접근할 수 있다. (Java는 class 기준)

| 표기 | 접근 범위 |
|---|---|
| (없음) | 현재 module과 하위 module |
| `pub(crate)` | 같은 crate 전체 |
| `pub` | 외부 crate까지 |

## use

경로를 현재 scope로 가져와 짧게 쓰게 한다. 파일 맨 위에 쓰는 게 관례이며, 가져오지 않아도 전체 경로로 쓸 수 있다.

```rust
use std::collections::HashMap;

fn main() {
    let a: HashMap<String, i32> = HashMap::new();
    let b = std::collections::HashMap::<String, i32>::new();   // use 없이 전체 경로
}
```

| 문법 | 의미 | 예 |
|---|---|---|
| `use a::B;` | 항목 하나 | `use std::fmt::Display;` |
| `use a::{B, C};` | 같은 경로에서 여러 개 | `use std::collections::{HashMap, HashSet};` |
| `use a::{self, B};` | module 자신과 항목 | `use std::io::{self, Read};` |
| `use a::*;` | 전부(glob) | `use std::collections::*;` |
| `use a::B as C;` | 이름 바꾸기 | `use std::io::Result as IoResult;` |
| `pub use a::B;` | 가져오면서 다시 공개(re-export) | `pub use user::User;` |

경로의 시작점은 세 가지다.

| 시작 | 기준 |
|---|---|
| `crate::` | 현재 crate의 루트(`main.rs`) |
| `self::` | 현재 module |
| `super::` | 부모 module |

- 함수는 `use a::func;`보다 `use a; a::func()`처럼 module까지만 가져오는 게 관례다. 어디서 온 함수인지 보인다. `struct`, `enum`, `trait`은 이름 자체를 가져온다.
- 이름이 겹치면 컴파일 에러(E0252)다. `as`로 바꾸거나 module 경로로 구분한다.
- glob(`*`)은 이름 출처가 불분명해지므로 테스트(`use super::*;`)나 prelude 정도에만 쓴다.
- `Vec`, `String`, `Option`, `Result`, `Box`는 prelude라 `use` 없이 쓴다.
- `mod`는 파일을 module로 **포함**하고, `use`는 이미 있는 경로를 **줄여 쓴다**. `use`만으로는 파일이 포함되지 않는다.

## 크레이트와 패키지

## 파일 이름 규칙

파일 이름은 module 이름이므로 타입 이름과 일치할 필요가 없다. 한 파일에 `struct`를 여러 개 둘 수 있다.

| 대상 | 표기 | 예 |
|---|---|---|
| 파일, module, function, 변수 | `snake_case` | `user_session.rs` |
| `struct`, `enum`, `trait` | `PascalCase` | `UserSession` |
| 상수 | `SCREAMING_SNAKE_CASE` | `MAX_RETRY` |

관련된 타입은 주제별로 한 파일에 모은다. 예를 들어 `user.rs`에 `User`, `UserRole`, `UserError`를 함께 둔다.
