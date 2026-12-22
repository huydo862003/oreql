use super::*;

/// BACKWARD is a PostgreSQL cursor movement keyword: in Hive it tokenizes as Identifier
#[test]
fn hive__tokenizer__unsupported_keywords__backward__should_tokenize_as_identifier() {
  assert_token_stream!(
    HiveDialect,
    "BACKWARD",
    r#"(Identifier "BACKWARD")
(Eof "")"#
  );
}
