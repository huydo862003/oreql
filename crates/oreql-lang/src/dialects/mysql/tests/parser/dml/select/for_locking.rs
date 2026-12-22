use super::*;

#[test]
fn mysql__select__for_update__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT * FROM t FOR UPDATE",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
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

#[test]
fn mysql__select__for_share__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT * FROM t FOR SHARE",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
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

#[test]
fn mysql__select__for_update_skip_locked__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT * FROM t WHERE id = 1 FOR UPDATE SKIP LOCKED",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "id")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))))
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

/// MySQL SELECT LOCK IN SHARE MODE: acquire shared row lock
#[test]
fn mysql__select__lock_in_share_mode__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT * FROM t LOCK IN SHARE MODE",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (MysqlLockInShareModeClause
    (Whitespace " ")
    (KeywordLock "LOCK")
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (KeywordShare "SHARE")
    (Whitespace " ")
    (KeywordMode "MODE")))"#
  );
}

/// MySQL SELECT FOR UPDATE NOWAIT: acquire lock immediately or fail (do not wait)
#[test]
fn mysql__select__for_update_nowait__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT * FROM t FOR UPDATE NOWAIT",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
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
