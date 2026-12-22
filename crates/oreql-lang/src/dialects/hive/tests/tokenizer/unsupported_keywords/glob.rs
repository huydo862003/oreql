use super::*;

/// GLOB is a SQLite-specific pattern operator: in Hive it tokenizes as Identifier
#[test]
fn hive__tokenizer__unsupported_keywords__glob__should_tokenize_as_identifier() {
  assert_token_stream!(
    HiveDialect,
    "GLOB",
    r#"(Identifier "GLOB")
(Eof "")"#
  );
}
