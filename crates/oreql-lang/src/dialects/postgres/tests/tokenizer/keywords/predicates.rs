use super::*;

/// ILIKE keyword
#[test]
fn postgres__tokenizer__keyword_ilike__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "ILIKE",
    r#"(KeywordIlike "ILIKE")
(Eof "")"#
  );
}

/// SIMILAR TO keyword (multi-token keyword)
#[test]
fn postgres__tokenizer__keyword_similar_to__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "SIMILAR TO",
    r#"(KeywordSimilarTo "SIMILAR TO")
(Eof "")"#
  );
}

#[test]
fn postgres__tokenizer__keywords__predicates__not__should_tokenize() {
  assert_tree!(
    PostgresDialect,
    "NOT TRUE",
    r#"(ErrorNode
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordTrue "TRUE"))"#
  );
}
