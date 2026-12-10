# Syntax 에러 색인

증상이나 에러 메시지 문구로 찾는다. "기록" 칸이 비어 있으면 아직 겪지 않은 에러.

## 기호를 빠뜨림

| 증상 | 에러 메시지 | 코드 | 기록 |
|---|---|---|---|
| 세미콜론을 안 씀 | ``expected `;` `` | 없음 | [세미콜론 누락](missing-semicolon.md) |
| 값 자리가 비어 있음 | `expected expression` | 없음 | |

## 닫지 않음

| 증상 | 에러 메시지 | 코드 | 기록 |
|---|---|---|---|
| 괄호를 안 닫음 | `unclosed delimiter` | 없음 | |
| 문자열 따옴표를 안 닫음 | `unterminated double quote string` | E0765 | |
| 블록 주석을 안 닫음 | `unterminated block comment` | E0758 | |
