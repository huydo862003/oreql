use super::*;

/// AFTER has no parser support in Hive: it tokenizes as Identifier
#[test]
fn hive__tokenizer__unsupported_keywords__after__should_tokenize_as_identifier() {
  assert_token_stream!(
    HiveDialect,
    "AFTER",
    r#"(Identifier "AFTER")
(Eof "")"#
  );
}
