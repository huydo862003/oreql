use super::*;

/// QUALIFY is a BigQuery/Snowflake/ClickHouse window filter clause - Oracle demotes it to Identifier
#[test]
fn oracle__tokenizer__unsupported_keywords__qualify__should_tokenize_as_identifier() {
  assert_token_stream!(
    OracleDialect,
    "QUALIFY",
    r#"(Identifier "QUALIFY")
(Eof "")"#
  );
}
