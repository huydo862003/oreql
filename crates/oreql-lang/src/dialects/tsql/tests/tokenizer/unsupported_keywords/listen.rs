use super::*;

/// LISTEN is a PostgreSQL-specific keyword not in TSQL, tokenizes as Identifier
#[test]
fn tsql__tokenizer__unsupported_keywords__listen__should_tokenize_as_identifier() {
  assert_token_stream!(
    TsqlDialect,
    "LISTEN",
    r#"(Identifier "LISTEN")
(Eof "")"#
  );
}
