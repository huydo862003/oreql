use super::*;

/// Databricks supports backtick-quoted identifiers
#[test]
fn databricks__tokenizer__identifiers__backtick_quoted__should_tokenize() {
  assert_token_stream!(
    DatabricksDialect,
    "`my_table`",
    r#"(Identifier "`my_table`")
(Eof "")"#
  );
}
