use super::*;

/// CALL is not supported in Hive: it tokenizes as Identifier
#[test]
fn hive__tokenizer__unsupported_keywords__call__should_tokenize_as_identifier() {
  assert_token_stream!(
    HiveDialect,
    "CALL",
    r#"(Identifier "CALL")
(Eof "")"#
  );
}
