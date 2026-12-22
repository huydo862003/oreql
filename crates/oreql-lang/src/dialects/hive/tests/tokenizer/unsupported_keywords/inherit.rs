use super::*;

/// INHERIT / INHERITS are PostgreSQL table inheritance keywords: in Hive they tokenize as Identifier
#[test]
fn hive__tokenizer__unsupported_keywords__inherit__should_tokenize_as_identifier() {
  assert_token_stream!(
    HiveDialect,
    "INHERIT",
    r#"(Identifier "INHERIT")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__unsupported_keywords__inherits__should_tokenize_as_identifier() {
  assert_token_stream!(
    HiveDialect,
    "INHERITS",
    r#"(Identifier "INHERITS")
(Eof "")"#
  );
}
