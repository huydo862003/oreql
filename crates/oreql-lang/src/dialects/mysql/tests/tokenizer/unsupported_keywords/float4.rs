use super::*;

/// FLOAT4 is a PostgreSQL FLOAT alias: in MySQL it tokenizes as Identifier
#[test]
fn mysql__tokenizer__unsupported_keywords__float4__should_tokenize_as_identifier() {
  assert_token_stream!(
    MysqlDialect,
    "FLOAT4",
    r#"(Identifier "FLOAT4")
(Eof "")"#
  );
}
