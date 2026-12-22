use super::*;

/// SIMILAR TO is a Postgres/DuckDB predicate: in T-SQL, SIMILAR alone tokenizes as Identifier
#[test]
fn tsql__tokenizer__unsupported_keywords__similar__should_tokenize_as_identifier() {
  assert_token_stream!(
    TsqlDialect,
    "SIMILAR",
    r#"(Identifier "SIMILAR")
(Eof "")"#
  );
}
