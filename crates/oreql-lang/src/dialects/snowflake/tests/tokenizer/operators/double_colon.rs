use super::*;

/// Snowflake :: type cast operator tokenizes as DColon
#[test]
fn snowflake__tokenizer__operators__double_colon__should_tokenize() {
  assert_token_stream!(
    SnowflakeDialect,
    "::",
    r#"(DColon "::")
(Eof "")"#
  );
}
