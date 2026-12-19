use super::*;

#[test]
fn oracle__tokenizer__single_quoted__should_tokenize() {
  assert_token_stream!(
    OracleDialect,
    "'hello'",
    r#"(String "'hello'")
(Eof "")"#
  );
}

#[test]
fn oracle__tokenizer__escaped_single_quote__should_tokenize() {
  assert_token_stream!(
    OracleDialect,
    "'it''s'",
    r#"(String "'it''s'")
(Eof "")"#
  );
}

#[test]
fn oracle__tokenizer__national_char_string__should_tokenize() {
  assert_token_stream!(
    OracleDialect,
    "N'hello'",
    r#"(String "N'hello'")
(Eof "")"#
  );
}

#[test]
fn oracle__tokenizer__q_quote_brackets__should_tokenize() {
  assert_token_stream!(
    OracleDialect,
    "q'[it's a test]'",
    r#"(String "q'[it's a test]'")
(Eof "")"#
  );
}

#[test]
fn oracle__tokenizer__q_quote_parens__should_tokenize() {
  assert_token_stream!(
    OracleDialect,
    "Q'(hello 'world')'",
    r#"(String "Q'(hello 'world')'")
(Eof "")"#
  );
}

#[test]
fn oracle__tokenizer__q_quote_custom_delimiter__should_tokenize() {
  assert_token_stream!(
    OracleDialect,
    "q'!it's!'",
    r#"(String "q'!it's!'")
(Eof "")"#
  );
}
