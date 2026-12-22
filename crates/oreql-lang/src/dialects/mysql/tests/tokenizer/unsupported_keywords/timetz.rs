use super::*;

/// TIMETZ is a PostgreSQL time-with-timezone abbreviation: in MySQL it tokenizes as Identifier
#[test]
fn mysql__tokenizer__unsupported_keywords__timetz__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "TIMETZ",
    r#"(Identifier "TIMETZ")
(Eof "")"#
  );
}
