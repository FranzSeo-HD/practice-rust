# E0616: private field에 접근

## 에러 메시지

```text
error[E0616]: field `email` of struct `User` is private
```

## 문제가 된 코드

```rust
// field_struct.rs
pub struct User {
    email: String,
}

// main.rs
println!("{}", u.email);
```

## 원인

`struct`에 `pub`을 붙여도 field는 private이다. 다른 module에서는 접근할 수 없다.

## 해결 방법

필요한 field에 `pub`을 붙인다.

```rust
pub struct User {
    pub email: String,
}
```

외부에서 직접 바꾸지 못하게 하려면 field는 private으로 두고 `new`와 읽기용 method를 `pub`으로 제공한다.
