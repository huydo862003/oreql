use super::*;

/// Snowflake $var session variable tokenizes as SessionParameter
#[test]
fn snowflake__tokenizer__operators__session_parameter__should_tokenize() {
  assert_token_stream!(
    SnowflakeDialect,
    "$my_var",
    r#"(SessionParameter "$my_var")
(Eof "")"#
  );
}
