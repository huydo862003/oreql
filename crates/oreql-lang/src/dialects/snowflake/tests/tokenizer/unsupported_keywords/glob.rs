use super::*;

/// GLOB is a SQLite-specific pattern operator: in Snowflake it tokenizes as Identifier
#[test]
fn snowflake__tokenizer__unsupported_keywords__glob__should_tokenize_as_identifier() {
  assert_token_stream!(
    SnowflakeDialect,
    "GLOB",
    r#"(Identifier "GLOB")
(Eof "")"#
  );
}
