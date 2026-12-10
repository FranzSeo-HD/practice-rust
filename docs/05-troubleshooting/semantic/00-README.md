# Semantic 에러 색인

증상으로 찾는다. "기록" 칸이 비어 있으면 아직 겪지 않은 에러.

## ownership과 borrow

| 증상 | 코드 | 기록 |
|---|---|---|
| 값을 넘긴 뒤에 다시 쓰려니 안 된다 | E0382 | [move된 값을 다시 사용](E0382-borrow-of-moved-value.md) |
| mutable reference를 두 개 만들 수 없다 | E0499 | |
| borrow 중인 값을 수정할 수 없다 | E0502 | |

## 변수와 타입

| 증상 | 코드 | 기록 |
|---|---|---|
| 변수 값을 바꿀 수 없다 | E0384 | [immutable 변수에 다시 대입](E0384-assign-twice-to-immutable.md) |
| 타입이 맞지 않는다고 한다 | E0308 | |

## 이름과 메서드

| 증상 | 코드 | 기록 |
|---|---|---|
| 변수나 함수를 찾을 수 없다고 한다 | E0425 | |
| 메서드가 없다고 한다 | E0599 | |
| struct에 그 field가 없다고 한다 | E0560, E0609 | [없는 field 이름 사용](E0560-unknown-struct-field.md) |
| field가 private이라고 한다 | E0616 | [private field에 접근](E0616-private-field.md) |

---

- 설명 보기: `rustc --explain E0382`
- 전체 목록: https://doc.rust-lang.org/error_codes/
