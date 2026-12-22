use super::*;

#[test]
fn databricks__tokenizer__delta__should_tokenize() {
  assert_token_stream!(
    DatabricksDialect,
    "DELTA",
    r#"(KeywordDelta "DELTA")
(Eof "")"#
  );
}
