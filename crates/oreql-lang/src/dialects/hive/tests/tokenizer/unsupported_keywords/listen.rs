use super::*;

/// LISTEN is a PostgreSQL-specific keyword: in Hive it tokenizes as Identifier
#[test]
fn hive__tokenizer__unsupported_keywords__listen__should_tokenize_as_identifier() {
  assert_token_stream!(
    HiveDialect,
    "LISTEN",
    r#"(Identifier "LISTEN")
(Eof "")"#
  );
}
