use super::*;

#[test]
fn databricks__tokenizer__zorder__should_tokenize() {
  assert_token_stream!(
    DatabricksDialect,
    "ZORDER",
    r#"(KeywordZorder "ZORDER")
(Eof "")"#
  );
}
