use super::*;

/// CONNECT BY as a compound keyword is Oracle-specific - SQLite does not support it
/// In SQLite, CONNECT and BY tokenize as separate keywords (KeywordConnect + KeywordBy)
#[test]
fn sqlite__tokenizer__unsupported_keywords__connect_by__should_tokenize_as_identifier_and_keyword()
{
  assert_token_stream!(
    SqliteDialect,
    "CONNECT BY",
    r#"(KeywordConnect "CONNECT")
(Whitespace " ")
(KeywordBy "BY")
(Eof "")"#
  );
}
