use super::*;

#[test]
fn duckdb__select__pivot__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "PIVOT t ON year USING sum(amount)",
    r#"(SelectStatement
  (KeywordPivot "PIVOT")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "year")
  (Whitespace " ")
  (KeywordUsing "USING")
  (CallExpression
    (Whitespace " ")
    (Identifier "sum")
    (LParen "(")
    (Identifier "amount")
    (RParen ")")))"#
  );
}

#[test]
fn duckdb__select__pivot__with_group_by__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "PIVOT t ON year USING sum(amount) GROUP BY dept",
    r#"(SelectStatement
  (KeywordPivot "PIVOT")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "year")
  (Whitespace " ")
  (KeywordUsing "USING")
  (CallExpression
    (Whitespace " ")
    (Identifier "sum")
    (LParen "(")
    (Identifier "amount")
    (RParen ")"))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (Whitespace " ")
    (Identifier "dept")))"#
  );
}

#[test]
fn duckdb__select__pivot__in_values__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "PIVOT t ON year IN (2020, 2021, 2022) USING sum(amount)",
    r#"(SelectStatement
  (KeywordPivot "PIVOT")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordOn "ON")
  (InExpression
    (Whitespace " ")
    (Identifier "year")
    (Whitespace " ")
    (KeywordIn "IN")
    (Whitespace " ")
    (LParen "(")
    (NumberLiteral
      (Number "2020"))
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "2021"))
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "2022"))
    (RParen ")"))
  (Whitespace " ")
  (KeywordUsing "USING")
  (CallExpression
    (Whitespace " ")
    (Identifier "sum")
    (LParen "(")
    (Identifier "amount")
    (RParen ")")))"#
  );
}

#[test]
fn duckdb__select__unpivot__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "UNPIVOT t ON y2020, y2021 INTO NAME year VALUE amount",
    r#"(SelectStatement
  (KeywordUnpivot "UNPIVOT")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "y2020")
  (Comma ",")
  (Whitespace " ")
  (Identifier "y2021")
  (Whitespace " ")
  (KeywordInto "INTO")
  (Whitespace " ")
  (Identifier "NAME")
  (Whitespace " ")
  (Identifier "year")
  (Whitespace " ")
  (Identifier "VALUE")
  (Whitespace " ")
  (Identifier "amount"))"#
  );
}

#[test]
fn duckdb__select__pivot__select_from__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM (PIVOT t ON year USING sum(amount)) AS piv",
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
    (TableExpression))
  (ErrorNode
    (Whitespace " ")
    (LParen "(")
    (KeywordPivot "PIVOT")
    (Whitespace " ")
    (Identifier "t")
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (Identifier "year")
    (Whitespace " ")
    (KeywordUsing "USING")
    (Whitespace " ")
    (Identifier "sum")
    (LParen "(")
    (Identifier "amount")
    (RParen ")")
    (RParen ")")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "piv")))"#
  );
}
