use super::*;

/// RETURNING is not supported in MySQL: it tokenizes as Identifier
#[test]
fn mysql__tokenizer__unsupported_keywords__returning__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "RETURNING",
    r#"(Identifier "RETURNING")
(Eof "")"#
  );
}
