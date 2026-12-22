use super::*;

/// SELECT HIGH_PRIORITY: gives the SELECT higher priority over INSERT/UPDATE
#[test]
fn mysql__select__high_priority__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT HIGH_PRIORITY col FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (KeywordHighPriority "HIGH_PRIORITY")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "col")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// SELECT STRAIGHT_JOIN: forces join order to match FROM clause
#[test]
fn mysql__select__straight_join_query_modifier__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT STRAIGHT_JOIN col FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (KeywordStraightJoin "STRAIGHT_JOIN")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "col")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// SELECT SQL_SMALL_RESULT: optimizer hint for small result set
#[test]
fn mysql__select__sql_small_result__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT SQL_SMALL_RESULT col FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (KeywordSqlSmallResult "SQL_SMALL_RESULT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "col")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// SELECT SQL_BIG_RESULT: optimizer hint for large result set
#[test]
fn mysql__select__sql_big_result__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT SQL_BIG_RESULT col FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (KeywordSqlBigResult "SQL_BIG_RESULT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "col")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// SELECT SQL_BUFFER_RESULT: force buffering of result
#[test]
fn mysql__select__sql_buffer_result__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT SQL_BUFFER_RESULT col FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (KeywordSqlBufferResult "SQL_BUFFER_RESULT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "col")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// SELECT SQL_CACHE: cache query result (removed in MySQL 8.0)
#[test]
fn mysql__select__sql_cache__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT SQL_CACHE col FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (KeywordSqlCache "SQL_CACHE")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "col")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// SELECT SQL_NO_CACHE: skip query cache
#[test]
fn mysql__select__sql_no_cache__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT SQL_NO_CACHE col FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (KeywordSqlNoCache "SQL_NO_CACHE")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "col")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// SELECT DISTINCTROW: alias for DISTINCT
#[test]
fn mysql__select__distinctrow__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT DISTINCTROW col FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (KeywordDistinctRow "DISTINCTROW")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "col")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
