use super::*;

/// FOR UPDATE clause locks selected rows
#[test]
fn base__select__for_update__should_parse() {
  assert_tree!(
    "SELECT a FROM t FOR UPDATE",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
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
    (KeywordUpdate "UPDATE")))"#
  );
}

/// FOR UPDATE NOWAIT - no wait if rows are locked
#[test]
fn base__select__for_update_nowait__should_parse() {
  assert_tree!(
    "SELECT a FROM t FOR UPDATE NOWAIT",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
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
    (KeywordNowait "NOWAIT")))"#
  );
}

/// FOR SHARE - shared lock (ISO SQL locking clause variant)
#[test]
fn base__select__for_share__should_parse() {
  assert_tree!(
    "SELECT a FROM t FOR SHARE",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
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
    (KeywordShare "SHARE")))"#
  );
}

/// FOR UPDATE SKIP LOCKED - skip already locked rows (ISO SQL: SKIP/LOCKED as identifiers in base)
#[test]
fn base__select__for_update_skip_locked__should_parse() {
  assert_tree!(
    "SELECT a FROM t FOR UPDATE SKIP LOCKED",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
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
