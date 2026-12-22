use super::*;

/// ABORT is a PostgreSQL/Redshift synonym for ROLLBACK - Hive does not support it
/// In Hive it tokenizes as Identifier
#[test]
fn hive__tokenizer__unsupported_keywords__abort__should_tokenize_as_identifier() {
  assert_token_stream!(
    HiveDialect,
    "ABORT",
    r#"(Identifier "ABORT")
(Eof "")"#
  );
}
