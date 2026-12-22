use super::*;

/// Databricks supports double-quoted identifiers
#[test]
fn databricks__tokenizer__identifiers__double_quoted__should_tokenize() {
  assert_token_stream!(
    DatabricksDialect,
    r#""my_table""#,
    r#"(Identifier "\"my_table\"")
(Eof "")"#
  );
}
