use super::*;

/// TRIGGER is a SQL trigger keyword - Databricks SQL has no trigger support, so it tokenizes as Identifier
#[test]
fn databricks__tokenizer__unsupported_keywords__trigger__should_tokenize_as_identifier() {
  assert_token_stream!(
    DatabricksDialect,
    "TRIGGER",
    r#"(Identifier "TRIGGER")
(Eof "")"#
  );
}
