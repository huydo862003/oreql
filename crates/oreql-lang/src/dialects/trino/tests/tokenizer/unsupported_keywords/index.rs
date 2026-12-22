use super::*;

/// INDEX has no parser support in Trino: it tokenizes as Identifier
#[test]
fn trino__tokenizer__unsupported_keywords__index__should_tokenize_as_identifier() {
  assert_token_stream!(
    TrinoDialect,
    "INDEX",
    r#"(Identifier "INDEX")
(Eof "")"#
  );
}
