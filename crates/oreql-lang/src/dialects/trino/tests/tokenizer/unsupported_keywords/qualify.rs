use super::*;

/// QUALIFY is not supported in Trino: it tokenizes as Identifier
#[test]
fn trino__tokenizer__unsupported_keywords__qualify__should_tokenize_as_identifier() {
  assert_token_stream!(
    TrinoDialect,
    "QUALIFY",
    r#"(Identifier "QUALIFY")
(Eof "")"#
  );
}
