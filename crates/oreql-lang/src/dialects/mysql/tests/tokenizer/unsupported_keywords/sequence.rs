use super::*;

/// SEQUENCE is not supported in MySQL (MySQL uses AUTO_INCREMENT instead): it tokenizes as Identifier
#[test]
fn mysql__tokenizer__unsupported_keywords__sequence__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "SEQUENCE",
    r#"(Identifier "SEQUENCE")
(Eof "")"#
  );
}
