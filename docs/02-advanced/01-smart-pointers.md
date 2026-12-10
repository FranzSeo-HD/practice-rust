# 스마트 포인터

## Box

값을 힙에 저장하고 단독 ownership을 갖는 스마트 포인터. 범위를 벗어나면 힙 메모리도 해제된다.

```rust
let a = 5;            // 스택
let b = Box::new(5);  // 스택의 포인터 → 힙의 값
let c = b;            // ownership move, 이후 b는 사용 불가
```

주로 쓰는 곳: 자기 자신을 포함하는 타입(트리, 연결 리스트), `Box<dyn Trait>`

## Rc와 RefCell
