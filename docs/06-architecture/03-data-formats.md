# 데이터 엔지니어링

## Parquet, Arrow, Delta Lake

| | 역할 |
|---|---|
| Parquet | 디스크 저장 (압축, 컬럼형) |
| Arrow | 메모리 처리와 시스템 간 전달 |
| Delta Lake | Parquet + 트랜잭션 로그(`_delta_log`). 로그를 거쳐 읽어야 한다 |

## Spark

핵심 연산(조인, 집계, 셔플)은 Tungsten 내부 형식. Arrow는 `toPandas()`, pandas UDF, Spark Connect 결과 전달 등에 쓴다.

## 네이티브 엔진

- Photon: Databricks의 C++ 벡터화 엔진
- Rust 계열: Polars, DataFusion, DataFusion Comet, delta-rs
