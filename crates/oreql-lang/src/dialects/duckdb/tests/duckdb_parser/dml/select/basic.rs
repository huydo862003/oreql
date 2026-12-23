use super::*;

#[test]
fn duckdb__select__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT 1",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

#[test]
fn duckdb__select__from_table__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT id, name FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "name")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn duckdb__select__schema_qualified__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT id FROM mydb.t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "mydb")
        (Dot ".")
        (Identifier "t")))))"#
  );
}

#[test]
fn duckdb__select__alias_as__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT id AS user_id FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (AliasExpression
        (Whitespace " ")
        (Identifier "id")
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "user_id"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn duckdb__select__star__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM t",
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
      (Identifier "t"))))"#
  );
}

#[test]
fn duckdb__select__distinct__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT DISTINCT id FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SetQuantifier
      (Whitespace " ")
      (KeywordDistinct "DISTINCT"))
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn duckdb__select__distinct_on__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT DISTINCT ON (col) col, v FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SetQuantifier
      (Whitespace " ")
      (KeywordDistinct "DISTINCT")
      (Whitespace " ")
      (KeywordOn "ON")
      (Whitespace " ")
      (LParen "(")
      (Identifier "col")
      (RParen ")"))
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "col")
      (Comma ",")
      (Whitespace " ")
      (Identifier "v")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn duckdb__select__all_quantifier__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT ALL id FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SetQuantifier
      (Whitespace " ")
      (KeywordAll "ALL"))
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn duckdb__select__count_distinct__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT count(DISTINCT id) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "count")
        (LParen "(")
        (SetQuantifier
          (KeywordDistinct "DISTINCT"))
        (Whitespace " ")
        (Identifier "id")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
