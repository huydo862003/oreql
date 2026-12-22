use super::*;

/// SAVEPOINT is not supported in Trino: it tokenizes as Identifier
#[test]
fn trino__tokenizer__unsupported_keywords__savepoint__should_tokenize_as_identifier() {
  assert_token_stream!(
    TrinoDialect,
    "SAVEPOINT",
    r#"(Identifier "SAVEPOINT")
(Eof "")"#
  );
}
