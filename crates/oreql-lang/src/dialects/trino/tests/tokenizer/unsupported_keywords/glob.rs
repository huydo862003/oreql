use super::*;

/// GLOB is a SQLite-specific pattern operator: in Trino it tokenizes as Identifier
#[test]
fn trino__tokenizer__unsupported_keywords__glob__should_tokenize_as_identifier() {
  assert_token_stream!(
    TrinoDialect,
    "GLOB",
    r#"(Identifier "GLOB")
(Eof "")"#
  );
}
