use super::*;

/// SEQUENCE is not supported in Hive: it tokenizes as Identifier
#[test]
fn hive__tokenizer__unsupported_keywords__sequence__should_tokenize_as_identifier() {
  assert_token_stream!(
    HiveDialect,
    "SEQUENCE",
    r#"(Identifier "SEQUENCE")
(Eof "")"#
  );
}
