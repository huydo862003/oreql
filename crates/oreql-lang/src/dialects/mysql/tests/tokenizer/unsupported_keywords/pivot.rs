use super::*;

/// PIVOT is not supported in MySQL: it tokenizes as Identifier
#[test]
fn mysql__tokenizer__unsupported_keywords__pivot__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "PIVOT",
    r#"(Identifier "PIVOT")
(Eof "")"#
  );
}
