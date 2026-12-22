use super::*;

/// Snowflake supports $$ heredoc strings
#[test]
fn snowflake__tokenizer__strings__dollar_quoted__should_tokenize() {
  assert_token_stream!(
    SnowflakeDialect,
    "$$hello$$",
    r#"(HeredocString "$$hello$$")
(Eof "")"#
  );
}
