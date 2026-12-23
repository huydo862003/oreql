use super::*;

#[test]
fn postgres__select__for_update_skip_locked__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT id FROM t FOR UPDATE SKIP LOCKED",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (ForUpdateClause
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordUpdate "UPDATE")
    (Whitespace " ")
    (Identifier "SKIP")
    (Whitespace " ")
    (Identifier "LOCKED")))"#
  );
}

#[test]
fn postgres__select__for_share_nowait__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT id FROM t FOR SHARE NOWAIT",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (ForUpdateClause
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordShare "SHARE")
    (Whitespace " ")
    (KeywordNowait "NOWAIT")))"#
  );
}
