use super::*;

/// BEFORE has no parser support in Hive: it tokenizes as Identifier
#[test]
fn hive__tokenizer__unsupported_keywords__before__should_tokenize_as_identifier() {
  assert_token_stream!(
    HiveDialect,
    "BEFORE",
    r#"(Identifier "BEFORE")
(Eof "")"#
  );
}
