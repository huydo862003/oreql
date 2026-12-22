use super::*;

/// RETURNING is a PostgreSQL DML clause keyword: in Hive it tokenizes as Identifier
#[test]
fn hive__tokenizer__unsupported_keywords__returning__should_tokenize_as_identifier() {
  assert_token_stream!(
    HiveDialect,
    "RETURNING",
    r#"(Identifier "RETURNING")
(Eof "")"#
  );
}
