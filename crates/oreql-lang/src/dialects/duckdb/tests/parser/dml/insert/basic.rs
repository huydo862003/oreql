use super::*;

/// DuckDB INSERT INTO t BY NAME SELECT ...: match columns by name
#[test]
fn duckdb__insert__by_name__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "INSERT INTO t BY NAME SELECT a, b FROM s",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t"))
  (DuckdbInsertByNameClause
    (Whitespace " ")
    (KeywordBy "BY")
    (Whitespace " ")
    (Identifier "NAME"))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "a")
        (Comma ",")
        (Whitespace " ")
        (Identifier "b")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "s")))))"#
  );
}

/// DuckDB INSERT INTO t BY POSITION VALUES (...): match columns by position
#[test]
fn duckdb__insert__by_position__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "INSERT INTO t BY POSITION VALUES (1, 2)",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t"))
  (DuckdbInsertByPositionClause
    (Whitespace " ")
    (KeywordBy "BY")
    (Whitespace " ")
    (KeywordPosition "POSITION"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (Comma ",")
      (NumberLiteral
        (Whitespace " ")
        (Number "2"))
      (RParen ")"))))"#
  );
}
