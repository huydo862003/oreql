use super::*;

/// Redshift standard single-quoted string
#[test]
fn redshift__tokenizer__strings__single_quoted__should_tokenize() {
  assert_token_stream!(
    RedshiftDialect,
    "'hello'",
    r#"(String "'hello'")
(Eof "")"#
  );
}

/// Redshift $$ heredoc string
#[test]
fn redshift__tokenizer__strings__dollar_quoted__should_tokenize() {
  assert_token_stream!(
    RedshiftDialect,
    "$$hello$$",
    r#"(HeredocString "$$hello$$")
(Eof "")"#
  );
}
