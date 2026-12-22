use super::*;

/// START WITH as a compound keyword is Oracle/sequence-specific - SQLite does not support sequences
/// In SQLite, START tokenizes as Identifier and WITH tokenizes as KeywordWith
#[test]
fn sqlite__tokenizer__unsupported_keywords__start_with__should_tokenize_as_separate_tokens() {
  assert_token_stream!(
    SqliteDialect,
    "START WITH",
    r#"(Identifier "START")
(Whitespace " ")
(KeywordWith "WITH")
(Eof "")"#
  );
}
