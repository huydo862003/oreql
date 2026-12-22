use super::*;

/// GLOB is a SQLite-specific pattern operator: in Databricks it tokenizes as Identifier
#[test]
fn databricks__tokenizer__unsupported_keywords__glob__should_tokenize_as_identifier() {
  assert_token_stream!(
    DatabricksDialect,
    "GLOB",
    r#"(Identifier "GLOB")
(Eof "")"#
  );
}
