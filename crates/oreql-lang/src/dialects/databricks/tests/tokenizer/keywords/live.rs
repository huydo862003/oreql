use super::*;

#[test]
fn databricks__tokenizer__live__should_tokenize() {
  assert_token_stream!(
    DatabricksDialect,
    "LIVE",
    r#"(KeywordLive "LIVE")
(Eof "")"#
  );
}
