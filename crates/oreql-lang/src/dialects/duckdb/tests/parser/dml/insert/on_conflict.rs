use super::*;

/// DuckDB INSERT ON CONFLICT DO NOTHING
#[test]
fn duckdb__insert__on_conflict__should_parse() {
  // ON CONFLICT DO NOTHING
  assert_tree!(
    DuckdbDialect,
    "INSERT INTO t VALUES (1) ON CONFLICT DO NOTHING",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (RParen ")")))
  (OnConflictClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordConflict "CONFLICT")
    (Whitespace " ")
    (KeywordDo "DO")
    (Whitespace " ")
    (KeywordNothing "NOTHING")))"#
  );
  // ON CONFLICT DO UPDATE SET
  assert_tree!(
    DuckdbDialect,
    "INSERT INTO t VALUES (1) ON CONFLICT DO UPDATE SET col = EXCLUDED.col",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (RParen ")")))
  (OnConflictClause
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordConflict "CONFLICT")
    (Whitespace " ")
    (KeywordDo "DO")
    (Whitespace " ")
    (KeywordUpdate "UPDATE")
    (SetClause
      (Whitespace " ")
      (KeywordSet "SET")
      (BinaryExpression
        (Whitespace " ")
        (Identifier "col")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (DotExpression
          (Whitespace " ")
          (Identifier "EXCLUDED")
          (Dot ".")
          (Identifier "col"))))))"#
  );
}

/// DuckDB INSERT INTO t SELECT ... RETURNING *
#[test]
fn duckdb__insert__returning_after_on_conflict__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "INSERT INTO t SELECT a FROM s RETURNING *",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t"))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "a")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "s"))))
  (ReturningClause
    (Whitespace " ")
    (KeywordReturning "RETURNING")
    (StarExpression
      (Whitespace " ")
      (Star "*"))))"#
  );
}

/// DuckDB INSERT INTO t VALUES (...) RETURNING expr AS alias
#[test]
fn duckdb__insert__returning_expr__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "INSERT INTO t VALUES (1, 'x') RETURNING *, id AS new_id",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'x'"))
      (RParen ")")))
  (ReturningClause
    (Whitespace " ")
    (KeywordReturning "RETURNING")
    (StarExpression
      (Whitespace " ")
      (Star "*"))
    (Comma ",")
    (AliasExpression
      (Whitespace " ")
      (Identifier "id")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (Identifier "new_id"))))"#
  );
}
