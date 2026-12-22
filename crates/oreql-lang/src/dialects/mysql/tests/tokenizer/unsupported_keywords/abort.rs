use super::*;

/// ABORT is a PostgreSQL/Redshift synonym for ROLLBACK - MySQL does not support it
/// In MySQL it tokenizes as Identifier
#[test]
fn mysql__tokenizer__unsupported_keywords__abort__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "ABORT",
    r#"(Identifier "ABORT")
(Eof "")"#
  );
}
