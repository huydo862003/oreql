use super::*;

/// TIMESTAMPTZ is a PostgreSQL timestamp-with-timezone abbreviation: in MySQL it tokenizes as Identifier
#[test]
fn mysql__tokenizer__unsupported_keywords__timestamptz__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "TIMESTAMPTZ",
    r#"(Identifier "TIMESTAMPTZ")
(Eof "")"#
  );
}
