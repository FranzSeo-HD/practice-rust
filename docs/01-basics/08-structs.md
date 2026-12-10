# 구조체

## 정의와 생성

## 메서드(impl)

## 메모리와 "값 없음"

Rust는 값을 그 자리에 직접 담는 것이 기본이다.

| 코드 | 메모리 |
|---|---|
| `struct Empty;` | 크기 0바이트, 할당 없음 |
| `let a: Option<User> = None;` | `User`가 들어갈 자리를 잡아 두고 None 표시 |
| `let b: Option<Box<User>> = None;` | 포인터 자리만 있고 힙 할당 없음 |
| `let u: User;` | 값을 넣기 전에는 읽을 수 없음 (컴파일 에러) |
