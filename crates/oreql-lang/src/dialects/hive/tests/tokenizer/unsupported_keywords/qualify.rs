use super::*;

/// QUALIFY is a BigQuery/Snowflake/ClickHouse window filter clause - Hive does not support it
#[test]
fn hive__tokenizer__unsupported_keywords__qualify__should_tokenize_as_identifier() {
  assert_token_stream!(
    HiveDialect,
    "QUALIFY",
    r#"(Identifier "QUALIFY")
(Eof "")"#
  );
}
