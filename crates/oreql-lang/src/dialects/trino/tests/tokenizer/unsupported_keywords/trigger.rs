use super::*;

/// TRIGGER has no parser support in Trino: it tokenizes as Identifier
#[test]
fn trino__tokenizer__unsupported_keywords__trigger__should_tokenize_as_identifier() {
  assert_token_stream!(
    TrinoDialect,
    "TRIGGER",
    r#"(Identifier "TRIGGER")
(Eof "")"#
  );
}
