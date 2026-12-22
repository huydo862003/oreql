use super::*;

/// DuckDB ASOF JOIN: time-series join matching the most recent preceding event
#[test]
fn duckdb__select__asof_join__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM trades t ASOF JOIN prices p ON t.symbol = p.symbol",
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
    (JoinExpression
      (TableExpression
        (TableAliasExpression
          (Whitespace " ")
          (Identifier "trades")
          (Whitespace " ")
          (Identifier "t")))
      (Whitespace " ")
      (KeywordAsof "ASOF")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (TableAliasExpression
          (Whitespace " ")
          (Identifier "prices")
          (Whitespace " ")
          (Identifier "p")))
      (JoinOnClause
        (Whitespace " ")
        (KeywordOn "ON")
        (BinaryExpression
          (DotExpression
            (Whitespace " ")
            (Identifier "t")
            (Dot ".")
            (Identifier "symbol"))
          (Operator
            (Whitespace " ")
            (Eq "="))
          (DotExpression
            (Whitespace " ")
            (Identifier "p")
            (Dot ".")
            (Identifier "symbol")))))))"#
  );
}

/// DuckDB LEFT SEMI JOIN: returns left rows that have at least one match in the right table
#[test]
fn duckdb__select__left_semi_join__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM t1 LEFT SEMI JOIN t2 ON t1.id = t2.id",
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
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "t1"))
      (Whitespace " ")
      (KeywordLeft "LEFT")
      (Whitespace " ")
      (KeywordSemi "SEMI")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (Whitespace " ")
        (Identifier "t2"))
      (JoinOnClause
        (Whitespace " ")
        (KeywordOn "ON")
        (BinaryExpression
          (DotExpression
            (Whitespace " ")
            (Identifier "t1")
            (Dot ".")
            (Identifier "id"))
          (Operator
            (Whitespace " ")
            (Eq "="))
          (DotExpression
            (Whitespace " ")
            (Identifier "t2")
            (Dot ".")
            (Identifier "id")))))))"#
  );
}

/// DuckDB LEFT ANTI JOIN: returns rows from left table with no match in right table
#[test]
fn duckdb__select__left_anti_join__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM t1 LEFT ANTI JOIN t2 ON t1.id = t2.id",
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
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "t1"))
      (Whitespace " ")
      (KeywordLeft "LEFT")
      (Whitespace " ")
      (KeywordAnti "ANTI")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (Whitespace " ")
        (Identifier "t2"))
      (JoinOnClause
        (Whitespace " ")
        (KeywordOn "ON")
        (BinaryExpression
          (DotExpression
            (Whitespace " ")
            (Identifier "t1")
            (Dot ".")
            (Identifier "id"))
          (Operator
            (Whitespace " ")
            (Eq "="))
          (DotExpression
            (Whitespace " ")
            (Identifier "t2")
            (Dot ".")
            (Identifier "id")))))))"#
  );
}

/// DuckDB POSITIONAL JOIN: joins two tables by row number position
#[test]
fn duckdb__select__positional_join__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM t1 POSITIONAL JOIN t2",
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
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "t1"))
      (Whitespace " ")
      (KeywordPositional "POSITIONAL")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (Whitespace " ")
        (Identifier "t2")))))"#
  );
}

/// DuckDB LATERAL subquery in FROM
#[test]
fn duckdb__select__lateral_subquery__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM range(3) t(i), LATERAL (SELECT i + 1) t2(j)",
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
        (CallExpression
          (Whitespace " ")
          (KeywordRange "range")
          (LParen "(")
          (NumberLiteral
            (Number "3"))
          (RParen ")"))
        (Whitespace " ")
        (Identifier "t")
        (LParen "(")
        (Identifier "i")
        (RParen ")")))
    (Comma ",")
    (TableExpression
      (TableAliasExpression
        (LateralExpression
          (Whitespace " ")
          (KeywordLateral "LATERAL")
          (SubqueryExpression
            (Whitespace " ")
            (LParen "(")
            (SelectStatement
              (SelectClause
                (KeywordSelect "SELECT")
                (SelectExpressionList
                  (BinaryExpression
                    (Whitespace " ")
                    (Identifier "i")
                    (Operator
                      (Whitespace " ")
                      (Plus "+"))
                    (NumberLiteral
                      (Whitespace " ")
                      (Number "1"))))))
            (RParen ")")))
        (Whitespace " ")
        (Identifier "t2")
        (LParen "(")
        (Identifier "j")
        (RParen ")")))))"#
  );
}
