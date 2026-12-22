use super::*;

/// DuckDB/Postgres row() row constructor
#[test]
fn duckdb__expressions__row_constructor__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "row(1, 'a')",
    r#"(RowExpression
  (KeywordRow "row")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'a'"))
  (RParen ")"))"#
  );
}

/// DuckDB array literal `[1, 2, 3]`
#[test]
fn duckdb__expressions__array__literal__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "[1, 2, 3]",
    r#"(ArrayExpression
  (LBracket "[")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "3"))
  (RBracket "]"))"#
  );
}

/// DuckDB map_extract and element_at functions
#[test]
fn duckdb__expressions__map_extract_element_at__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "map_extract(m, 'key')",
    r#"(CallExpression
  (Identifier "map_extract")
  (LParen "(")
  (Identifier "m")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'key'"))
  (RParen ")"))"#
  );
}

/// DuckDB ARRAY(SELECT col FROM tbl) subquery
#[test]
fn duckdb__array_subquery__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "ARRAY(SELECT col FROM tbl)",
    r#"(ArrayExpression
  (KeywordArray "ARRAY")
  (SubqueryExpression
    (LParen "(")
    (SelectStatement
      (SelectClause
        (KeywordSelect "SELECT")
        (SelectExpressionList
          (Whitespace " ")
          (Identifier "col")))
      (FromClause
        (Whitespace " ")
        (KeywordFrom "FROM")
        (TableExpression
          (Whitespace " ")
          (Identifier "tbl"))))
    (RParen ")")))"#
  );
}
