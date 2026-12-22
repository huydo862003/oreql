use super::*;

/// VOLATILE is a PostgreSQL function volatility modifier: in MySQL it tokenizes as Identifier
#[test]
fn mysql__tokenizer__unsupported_keywords__volatile__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "VOLATILE",
    r#"(Identifier "VOLATILE")
(Eof "")"#
  );
}
