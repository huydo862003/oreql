use super::*;

/// RELEASE SAVEPOINT is not supported in Trino - RELEASE tokenizes as Identifier
#[test]
fn trino__tokenizer__unsupported_keywords__release__should_tokenize_as_identifier() {
  assert_token_stream!(
    TrinoDialect,
    "RELEASE",
    r#"(Identifier "RELEASE")
(Eof "")"#
  );
}
