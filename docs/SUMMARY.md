# Rust 공부 노트

# 기본 문법

- [시작하기](01-basics/01-getting-started.md)
- [주석](01-basics/02-comments.md)
- [변수와 상수](01-basics/03-variables.md)
- [데이터 타입](01-basics/04-data-types.md)
- [함수](01-basics/05-functions.md)
- [제어 흐름](01-basics/06-control-flow.md)
- [ownership](01-basics/07-ownership.md)
- [구조체](01-basics/08-structs.md)
- [열거형과 패턴 매칭](01-basics/09-enums-match.md)
- [컬렉션](01-basics/10-collections.md)
- [에러 처리](01-basics/11-error-handling.md)
- [제네릭, 트레이트, 라이프타임](01-basics/12-generics-traits-lifetimes.md)
- [클로저와 이터레이터](01-basics/13-closures-iterators.md)
- [모듈](01-basics/14-modules.md)
- [테스트](01-basics/15-testing.md)
- [기호와 예약어](01-basics/16-symbols-keywords.md)

# 심화

- [스마트 포인터](02-advanced/01-smart-pointers.md)
- [동시성](02-advanced/02-concurrency.md)
- [비동기](02-advanced/03-async.md)
- [매크로](02-advanced/04-macros.md)
- [unsafe](02-advanced/05-unsafe.md)

# 도구

- [Cargo](03-tools/01-cargo.md)
- [rustup](03-tools/02-rustup.md)
- [코드 품질 도구](03-tools/03-code-quality.md)

# 프레임워크

- [자주 쓰는 크레이트](04-frameworks/01-common-crates.md)
- [Tokio (비동기 런타임)](04-frameworks/02-tokio.md)
- [웹](04-frameworks/03-web.md)
- [기타](04-frameworks/04-others.md)

# 트러블슈팅

- [기록 양식](05-troubleshooting/00-template.md)
  - [Semantic 에러 색인](05-troubleshooting/semantic/00-README.md)
  - [E0382: move된 값을 다시 사용](05-troubleshooting/semantic/E0382-borrow-of-moved-value.md)
  - [E0384: immutable 변수에 다시 대입](05-troubleshooting/semantic/E0384-assign-twice-to-immutable.md)
  - [E0560 / E0609: 없는 field 이름 사용](05-troubleshooting/semantic/E0560-unknown-struct-field.md)
  - [E0616: private field에 접근](05-troubleshooting/semantic/E0616-private-field.md)
  - [Syntax 에러 색인](05-troubleshooting/syntax/00-README.md)
  - [세미콜론 누락](05-troubleshooting/syntax/missing-semicolon.md)

# 아키텍처

- [세션 관리](06-architecture/01-session.md)
- [Spring과 Rust 함께 쓰기](06-architecture/02-spring-and-rust.md)
- [데이터 엔지니어링](06-architecture/03-data-formats.md)
- [배포](06-architecture/04-deployment.md)

