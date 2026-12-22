use super::*;

/// ClickHouse ARRAY JOIN: unnests an array column into rows
#[test]
fn clickhouse__select__array_join__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT * FROM users ARRAY JOIN interests",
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
      (Identifier "users")))
  (ArrayJoinClause
    (Whitespace " ")
    (KeywordArray "ARRAY")
    (Whitespace " ")
    (KeywordJoin "JOIN")
    (TableExpression
      (Whitespace " ")
      (Identifier "interests"))))"#
  );
}

/// ClickHouse LEFT ARRAY JOIN - LEFT is consumed as a table alias by parse_from_tables (known limitation)
/// The ARRAY JOIN clause itself parses correctly: only the LEFT qualifier is lost
#[test]
fn clickhouse__select__left_array_join__left_consumed_as_alias() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT * FROM t LEFT ARRAY JOIN arr",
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
      (TableAliasExpression
        (Whitespace " ")
        (Identifier "t")
        (Whitespace " ")
        (KeywordLeft "LEFT"))))
  (ArrayJoinClause
    (Whitespace " ")
    (KeywordArray "ARRAY")
    (Whitespace " ")
    (KeywordJoin "JOIN")
    (TableExpression
      (Whitespace " ")
      (Identifier "arr"))))"#
  );
}

/// ClickHouse ARRAY JOIN with multiple arrays
#[test]
fn clickhouse__select__array_join_multiple__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT * FROM t ARRAY JOIN arr1 AS a, arr2 AS b",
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
  (ArrayJoinClause
    (Whitespace " ")
    (KeywordArray "ARRAY")
    (Whitespace " ")
    (KeywordJoin "JOIN")
    (TableExpression
      (TableAliasExpression
        (Whitespace " ")
        (Identifier "arr1")
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "a")))
    (Comma ",")
    (TableExpression
      (TableAliasExpression
        (Whitespace " ")
        (Identifier "arr2")
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "b")))))"#
  );
}
