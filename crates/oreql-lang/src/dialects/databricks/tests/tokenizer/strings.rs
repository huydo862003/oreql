use super::*;

/// Databricks single-quoted string tokenizes as String
#[test]
fn databricks__tokenizer__strings__single_quoted__should_tokenize() {
  assert_token_stream!(
    DatabricksDialect,
    "'hello'",
    r#"(String "'hello'")
(Eof "")"#
  );
}
