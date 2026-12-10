# 웹

## Axum

## Actix Web

## SQLx (DB)

## 세션 만료

시간이 지나도 저절로 해제되지 않는다. 만료 시각을 저장하고 저장소에서 지워야 한다(요청 때 확인 + 주기적 청소). 실제로는 `tower-sessions`나 Redis TTL을 쓴다.

```rust
use std::collections::HashMap;
use std::time::{Duration, Instant};

struct Session {
    user: String,
    expires_at: Instant,
}

fn main() {
    let mut store = HashMap::new();
    store.insert(1, Session {
        user: "Kim".to_string(),
        expires_at: Instant::now() + Duration::from_secs(30 * 60), // 30분
    });

    // 만료 안 된 것만 남김 (지워진 세션은 이때 해제)
    store.retain(|_, s| s.expires_at > Instant::now());

    println!("{}", store[&1].user); // Kim
}
```
