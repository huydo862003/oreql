use super::*;

/// TABLESPACE is a PostgreSQL/Oracle storage keyword: in Hive it tokenizes as Identifier
#[test]
fn hive__tokenizer__unsupported_keywords__tablespace__should_tokenize_as_identifier() {
  assert_token_stream!(
    HiveDialect,
    "TABLESPACE",
    r#"(Identifier "TABLESPACE")
(Eof "")"#
  );
}
