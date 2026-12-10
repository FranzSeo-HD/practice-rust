# unsafe

## unsafe 블록

원시 포인터(`*const T`, `*mut T`)는 일반 코드에서 만들 수 있지만, 읽고 쓰는 것은 `unsafe` 안에서만 된다.

```rust
fn main() {
    let mut x = 5;
    let p = &mut x as *mut i32;

    unsafe {
        *p = 10;
    }

    println!("{x} {p:p}"); // 10 0x...
}
```

`unsafe`는 검사를 전부 끄는 것이 아니라 "이 부분의 안전은 내가 책임진다"는 표시다.

## FFI
