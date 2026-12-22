use super::*;

/// Tests that NULL is tokenized as KeywordNull
#[test]
fn mysql__null_literal__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "NULL",
    r#"(KeywordNull "NULL")
(Eof "")"#
  );
}

#[test]
fn mysql__tokenizer__nulls__null_literal__should_tokenize() {
  assert_tree!(
    MysqlDialect,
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
