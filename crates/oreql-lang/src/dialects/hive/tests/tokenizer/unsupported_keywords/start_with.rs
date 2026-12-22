use super::*;

/// START WITH as a compound keyword is Oracle/sequence-specific - Hive does not support sequences
/// In Hive, START tokenizes as Identifier and WITH tokenizes as KeywordWith
#[test]
fn hive__tokenizer__unsupported_keywords__start_with__should_tokenize_as_separate_tokens() {
  assert_token_stream!(
    HiveDialect,
    "START WITH",
    r#"(Identifier "START")
(Whitespace " ")
(KeywordWith "WITH")
(Eof "")"#
  );
}
