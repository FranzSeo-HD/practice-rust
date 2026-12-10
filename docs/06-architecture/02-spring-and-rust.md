# Spring과 Rust 함께 쓰기

## 구성

```
A) Nginx ─┬→ Spring (업무 로직)
          └→ Rust   (고부하 API)

B) Nginx → Spring → (HTTP/gRPC) → Rust (연산)
```

## 따져볼 것

- 인증/세션 공유: JWT 또는 Redis. Spring Session은 직렬화를 JSON으로 바꿔야 Rust가 읽는다.
- 호출 구간: 타임아웃, 재시도, 서킷 브레이커
- 운영 이원화: 빌드, 배포, 모니터링, 인력
- DB 공유는 스키마 변경을 어렵게 한다.

## 도입 판단

병목은 DB인 경우가 많다. 측정 → 쿼리/인덱스 → 커넥션 풀 → 캐시 → 언어 순서로 본다.

Rust가 효과적인 곳: CPU 작업, 캐시 위주 고트래픽 API, GC로 p99가 튀는 서비스, 메모리 비용이 큰 경우.
