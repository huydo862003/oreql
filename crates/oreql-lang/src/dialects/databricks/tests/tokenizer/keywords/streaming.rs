use super::*;

#[test]
fn databricks__tokenizer__streaming__should_tokenize() {
  assert_token_stream!(
    DatabricksDialect,
    "STREAMING",
    r#"(KeywordStreaming "STREAMING")
(Eof "")"#
  );
}
