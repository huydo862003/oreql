use super::*;

/// Tests that NULL is tokenized as KeywordNull
#[test]
fn sqlite__null_literal__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "NULL",
    r#"(KeywordNull "NULL")
(Eof "")"#
  );
}

/// Tests that null keyword is case insensitive
#[test]
fn sqlite__null_case_insensitive__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "null",
    r#"(KeywordNull "null")
(Eof "")"#
  );
}

#[test]
fn sqlite__tokenizer__nulls__null_literal__should_tokenize() {
  assert_tree!(
    SqliteDialect,
    "SELECT NULL",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (NullLiteral
        (Whitespace " ")
        (KeywordNull "NULL")))))"#
  );
}
