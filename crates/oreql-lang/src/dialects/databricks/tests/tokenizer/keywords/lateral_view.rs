use super::*;

#[test]
fn databricks__tokenizer__lateral_view__should_tokenize() {
  assert_token_stream!(
    DatabricksDialect,
    "LATERAL VIEW",
    r#"(KeywordLateralView "LATERAL VIEW")
(Eof "")"#
  );
}
