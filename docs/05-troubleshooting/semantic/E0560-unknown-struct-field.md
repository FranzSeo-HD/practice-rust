# E0560 / E0609: 없는 field 이름 사용

## 에러 메시지

```text
error[E0560]: struct `User` has no field named `name`
error[E0609]: no field `name` on type `User`
```

## 문제가 된 코드

```rust
pub struct User {
    username: String,
}

let u = User { name: String::from("kim") };  // E0560: 생성할 때
println!("{}", u.name);                      // E0609: 읽을 때
```

## 원인

`struct`에 정의한 field 이름(`username`)과 사용한 이름(`name`)이 다르다.

## 해결 방법

정의에 있는 이름을 그대로 사용한다.
