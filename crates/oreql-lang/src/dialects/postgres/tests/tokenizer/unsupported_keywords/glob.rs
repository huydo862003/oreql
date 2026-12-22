use super::*;

/// GLOB is a SQLite-specific pattern operator: in Postgres it tokenizes as Identifier
#[test]
fn postgres__tokenizer__unsupported_keywords__glob__should_tokenize_as_identifier() {
  assert_token_stream!(
    PostgresDialect,
    "GLOB",
    r#"(Identifier "GLOB")
(Eof "")"#
  );
}
