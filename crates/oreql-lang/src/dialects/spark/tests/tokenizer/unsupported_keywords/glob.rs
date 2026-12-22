use super::*;

/// GLOB is a SQLite-specific pattern operator: in Spark it tokenizes as Identifier
#[test]
fn spark__tokenizer__unsupported_keywords__glob__should_tokenize_as_identifier() {
  assert_token_stream!(
    SparkDialect,
    "GLOB",
    r#"(Identifier "GLOB")
(Eof "")"#
  );
}
