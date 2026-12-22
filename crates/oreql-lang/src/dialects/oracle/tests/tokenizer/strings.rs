use super::*;

// Oracle supports N'...' national character strings
#[test]
fn oracle__tokenizer__national_char_string__should_tokenize() {
  assert_token_stream!(
    OracleDialect,
    "N'hello'",
    r#"(String "N'hello'")
(Eof "")"#
  );
}

// Oracle supports q'[...]' alternative quoting
#[test]
fn oracle__tokenizer__q_quote_brackets__should_tokenize() {
  assert_token_stream!(
    OracleDialect,
    "q'[it's a test]'",
    r#"(String "q'[it's a test]'")
(Eof "")"#
  );
}

// Oracle supports custom delimiters for alternative quoting
#[test]
fn oracle__tokenizer__q_quote_custom_delimiter__should_tokenize() {
  assert_token_stream!(
    OracleDialect,
    "q'!it's!'",
    r#"(String "q'!it's!'")
(Eof "")"#
  );
}
