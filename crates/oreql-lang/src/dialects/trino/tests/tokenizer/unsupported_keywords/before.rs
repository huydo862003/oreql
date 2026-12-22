use super::*;

/// BEFORE is a trigger keyword - Trino does not support triggers, so it tokenizes as Identifier
#[test]
fn trino__tokenizer__unsupported_keywords__before__should_tokenize_as_identifier() {
  assert_token_stream!(
    TrinoDialect,
    "BEFORE",
    r#"(Identifier "BEFORE")
(Eof "")"#
  );
}
