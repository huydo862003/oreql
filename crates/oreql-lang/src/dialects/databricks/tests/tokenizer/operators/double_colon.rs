use super::*;

/// Databricks :: type cast operator tokenizes as DColon
#[test]
fn databricks__tokenizer__operators__double_colon__should_tokenize() {
  assert_token_stream!(
    DatabricksDialect,
    "::",
    r#"(DColon "::")
(Eof "")"#
  );
}
