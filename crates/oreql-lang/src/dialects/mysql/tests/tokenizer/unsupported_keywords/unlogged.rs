use super::*;

/// UNLOGGED is a PostgreSQL table feature: in MySQL it tokenizes as Identifier
#[test]
fn mysql__tokenizer__unsupported_keywords__unlogged__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "UNLOGGED",
    r#"(Identifier "UNLOGGED")
(Eof "")"#
  );
}
