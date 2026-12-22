use super::*;

/// VACUUM is not a MySQL keyword: it tokenizes as Identifier
#[test]
fn mysql__tokenizer__unsupported_keywords__vacuum__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "VACUUM",
    r#"(Identifier "VACUUM")
(Eof "")"#
  );
}
