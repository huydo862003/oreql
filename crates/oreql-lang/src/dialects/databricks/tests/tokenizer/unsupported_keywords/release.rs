use super::*;

/// RELEASE SAVEPOINT is not supported in Databricks SQL - RELEASE tokenizes as Identifier
#[test]
fn databricks__tokenizer__unsupported_keywords__release__should_tokenize_as_identifier() {
  assert_token_stream!(
    DatabricksDialect,
    "RELEASE",
    r#"(Identifier "RELEASE")
(Eof "")"#
  );
}
