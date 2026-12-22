use super::*;

#[test]
fn databricks__tokenizer__optimize__should_tokenize() {
  assert_token_stream!(
    DatabricksDialect,
    "OPTIMIZE",
    r#"(KeywordOptimize "OPTIMIZE")
(Eof "")"#
  );
}
