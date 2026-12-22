use super::*;

/// DuckDB INSERT ON CONFLICT (col) DO UPDATE SET ... WHERE cond
#[test]
fn duckdb__insert__on_conflict_with_target_and_where__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "INSERT INTO t VALUES (1) ON CONFLICT (id) DO UPDATE SET col = EXCLUDED.col WHERE t.col IS NULL",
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
    (LParen "(")
    (Identifier "id")
    (RParen ")")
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
          (Identifier "col"))))
    (WhereClause
      (Whitespace " ")
      (KeywordWhere "WHERE")
      (IsExpression
        (DotExpression
          (Whitespace " ")
          (Identifier "t")
          (Dot ".")
          (Identifier "col"))
        (Whitespace " ")
        (KeywordIs "IS")
        (NullLiteral
          (Whitespace " ")
          (KeywordNull "NULL"))))))"#
  );
}

/// DuckDB INSERT RETURNING *
#[test]
fn duckdb__insert__returning__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "INSERT INTO t VALUES (1, 'x') RETURNING *",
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
      (Star "*"))))"#
  );
}
