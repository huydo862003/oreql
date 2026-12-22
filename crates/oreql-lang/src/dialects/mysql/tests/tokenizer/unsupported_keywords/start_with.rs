use super::*;

/// START WITH as a compound keyword is Oracle/sequence-specific - MySQL does not support sequences
/// In MySQL, START tokenizes as KeywordStart and WITH tokenizes as KeywordWith
#[test]
fn mysql__tokenizer__unsupported_keywords__start_with__should_tokenize_as_separate_tokens() {
  assert_token_stream!(
    MysqlDialect,
    "START WITH",
    r#"(KeywordStart "START")
(Whitespace " ")
(KeywordWith "WITH")
(Eof "")"#
  );
}
