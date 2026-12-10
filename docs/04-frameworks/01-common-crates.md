# 자주 쓰는 크레이트

## Serde (직렬화)

JSON ↔ 객체 변환 (Java의 Jackson 역할). `serde`(derive 기능)와 `serde_json` 의존성이 필요하다.

```rust
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct User {
    name: String,
    age: u32,
}

let u: User = serde_json::from_str(r#"{"name":"Kim","age":20}"#)?; // JSON → 객체
let json = serde_json::to_string(&u)?;                             // 객체 → JSON
```

### 직렬화 포맷

Serde는 포맷이 아니라 직렬화 틀이다. 포맷은 용도에 따라 고른다.

| 용도 | 많이 쓰는 것 |
|---|---|
| 웹 API | JSON (`serde_json`) |
| 서비스 간 통신 | Protobuf (`prost`, gRPC는 `tonic`) |
| Rust끼리 바이너리 | `postcard`, `bitcode`, `wincode` |
| 역직렬화 비용 최소화 | `rkyv` |
| 데이터 분석 | Arrow, Parquet |

`bincode`는 유지보수 중단 ([RUSTSEC-2025-0141](https://rustsec.org/advisories/RUSTSEC-2025-0141), 2025-12).

## anyhow, thiserror (에러 처리)

## clap (CLI)
