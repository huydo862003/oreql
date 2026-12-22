use super::*;

/// VACUUM is a postgres-only keyword: in Snowflake it tokenizes as Identifier
#[test]
fn snowflake__tokenizer__unsupported_keywords__vacuum__should_tokenize_as_identifier() {
  assert_token_stream!(
    SnowflakeDialect,
    "VACUUM",
    r#"(Identifier "VACUUM")
(Eof "")"#
  );
}
