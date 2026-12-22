use super::*;

/// SAVEPOINT is not supported in Databricks SQL: it tokenizes as Identifier
#[test]
fn databricks__tokenizer__unsupported_keywords__savepoint__should_tokenize_as_identifier() {
  assert_token_stream!(
    DatabricksDialect,
    "SAVEPOINT",
    r#"(Identifier "SAVEPOINT")
(Eof "")"#
  );
}
