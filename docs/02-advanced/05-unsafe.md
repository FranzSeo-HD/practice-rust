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

### unsafe가 필요한 작업

`unsafe` 블록 안에서만 할 수 있는 작업은 다섯 가지다.

| 작업 | 예 |
|---|---|
| 원시 포인터 역참조 | `*p` |
| `unsafe fn` 호출 | `Pin::new_unchecked(x)` |
| `static mut` 읽기, 쓰기 | |
| `unsafe trait` 구현 | `Send`, `Sync` |
| union field 접근 | |

그 외 규칙(ownership, borrow, 타입 검사)은 `unsafe` 안에서도 그대로 적용된다.

### 표준 라이브러리의 unsafe

`Vec`, `Box`, `Option` 같은 표준 라이브러리 내부에도 `unsafe`가 있다. 컴파일러가 증명할 수 없는 안전성을 코드 작성자가 직접 보증하는 부분이며, 보증 근거를 `// SAFETY:` 주석으로 적는 것이 관례다.

```rust
// core/src/option.rs
// SAFETY: `x` is guaranteed to be pinned because it comes from `self`
// which is pinned.
Some(x) => unsafe { Some(Pin::new_unchecked(x)) },
```

`unsafe`를 라이브러리 내부에 가두고 바깥에는 안전한 API(`safe abstraction`)만 노출하는 것이 Rust의 설계 방식이다. 일반 application 코드에서는 거의 쓰지 않는다.

## FFI
