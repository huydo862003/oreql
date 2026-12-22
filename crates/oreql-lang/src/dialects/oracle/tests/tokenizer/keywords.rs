use super::*;

#[test]
fn oracle__tokenizer__hierarchical_keywords__should_tokenize() {
  assert_token_stream!(
    OracleDialect,
    "START WITH CONNECT BY PRIOR",
    r#"(KeywordStartWith "START WITH")
(Whitespace " ")
(KeywordConnectBy "CONNECT BY")
(Whitespace " ")
(KeywordPrior "PRIOR")
(Eof "")"#
  );
}

#[test]
fn oracle__tokenizer__merge_and_fetch_keywords__should_tokenize() {
  assert_token_stream!(
    OracleDialect,
    "MERGE FETCH FIRST ROWS ONLY",
    r#"(KeywordMerge "MERGE")
(Whitespace " ")
(KeywordFetch "FETCH")
(Whitespace " ")
(KeywordFirst "FIRST")
(Whitespace " ")
(KeywordRows "ROWS")
(Whitespace " ")
(KeywordOnly "ONLY")
(Eof "")"#
  );
}

#[test]
fn oracle__tokenizer__keywords__function__should_tokenize() {
  assert_tree!(
    OracleDialect,
    "FUNCTION",
    r#"(ErrorNode
  (KeywordFunction "FUNCTION"))"#
  );
}
