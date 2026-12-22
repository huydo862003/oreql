use super::*;

/// CONNECT BY as a compound keyword is Oracle-specific - MySQL does not support it
/// In MySQL, CONNECT and BY tokenize as separate keywords (KeywordConnect + KeywordBy)
#[test]
fn mysql__tokenizer__unsupported_keywords__connect_by__should_tokenize_as_identifier_and_keyword() {
  assert_token_stream!(
    MysqlDialect,
    "CONNECT BY",
    r#"(KeywordConnect "CONNECT")
(Whitespace " ")
(KeywordBy "BY")
(Eof "")"#
  );
}
