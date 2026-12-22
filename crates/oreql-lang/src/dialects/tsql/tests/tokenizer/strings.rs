use super::*;

/// TSQL single-quoted string tokenizes as String
#[test]
fn tsql__tokenizer__strings__single_quoted__should_tokenize() {
  assert_token_stream!(
    TsqlDialect,
    "'hello'",
    r#"(String "'hello'")
(Eof "")"#
  );
}

/// TSQL N-prefixed string tokenizes as NationalString
#[test]
fn tsql__tokenizer__strings__national_prefix__should_tokenize() {
  assert_token_stream!(
    TsqlDialect,
    "N'hello'",
    r#"(NationalString "N'hello'")
(Eof "")"#
  );
}
