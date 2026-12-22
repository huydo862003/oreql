use super::*;

/// CONNECT BY as a compound keyword is Oracle-specific - Postgres does not support it
/// In Postgres, CONNECT and BY tokenize as separate keywords (KeywordConnect + KeywordBy)
#[test]
fn postgres__tokenizer__unsupported_keywords__connect_by__should_tokenize_as_identifier_and_keyword()
 {
  assert_token_stream!(
    PostgresDialect,
    "CONNECT BY",
    r#"(KeywordConnect "CONNECT")
(Whitespace " ")
(KeywordBy "BY")
(Eof "")"#
  );
}
