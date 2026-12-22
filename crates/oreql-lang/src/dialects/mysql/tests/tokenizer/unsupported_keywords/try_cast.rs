use super::*;

/// TRY_CAST is not supported in MySQL: it tokenizes as Identifier
#[test]
fn mysql__tokenizer__unsupported_keywords__try_cast__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "TRY_CAST",
    r#"(Identifier "TRY_CAST")
(Eof "")"#
  );
}
