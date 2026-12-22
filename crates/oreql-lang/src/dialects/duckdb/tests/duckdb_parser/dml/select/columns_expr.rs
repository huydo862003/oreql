use super::*;

#[test]
fn duckdb__select__columns_star__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT COLUMNS(*) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (KeywordColumns "COLUMNS")
        (LParen "(")
        (StarExpression
          (Star "*"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn duckdb__select__columns_regex__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT COLUMNS('col_.*') FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (KeywordColumns "COLUMNS")
        (LParen "(")
        (StringLiteral
          (String "'col_.*'"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn duckdb__select__columns_exclude__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * EXCLUDE (id) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (SelectExceptClause
        (StarExpression
          (Whitespace " ")
          (Star "*"))
        (Whitespace " ")
        (KeywordExclude "EXCLUDE")
        (SelectExceptColumnList
          (Whitespace " ")
          (LParen "(")
          (Identifier "id")
          (RParen ")")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn duckdb__select__columns_exclude_multi__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * EXCLUDE (id, created_at) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (SelectExceptClause
        (StarExpression
          (Whitespace " ")
          (Star "*"))
        (Whitespace " ")
        (KeywordExclude "EXCLUDE")
        (SelectExceptColumnList
          (Whitespace " ")
          (LParen "(")
          (Identifier "id")
          (Comma ",")
          (Whitespace " ")
          (Identifier "created_at")
          (RParen ")")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn duckdb__select__columns_replace__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * REPLACE (id * 2 AS id) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (SelectReplaceClause
        (StarExpression
          (Whitespace " ")
          (Star "*"))
        (Whitespace " ")
        (KeywordReplace "REPLACE")
        (Whitespace " ")
        (LParen "(")
        (AliasExpression
          (BinaryExpression
            (Identifier "id")
            (Operator
              (Whitespace " ")
              (Star "*"))
            (NumberLiteral
              (Whitespace " ")
              (Number "2")))
          (Whitespace " ")
          (KeywordAs "AS")
          (Whitespace " ")
          (Identifier "id"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn duckdb__select__columns_exclude_and_replace__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * EXCLUDE (created_at) REPLACE (id * 2 AS id) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (SelectReplaceClause
        (SelectExceptClause
          (StarExpression
            (Whitespace " ")
            (Star "*"))
          (Whitespace " ")
          (KeywordExclude "EXCLUDE")
          (SelectExceptColumnList
            (Whitespace " ")
            (LParen "(")
            (Identifier "created_at")
            (RParen ")")))
        (Whitespace " ")
        (KeywordReplace "REPLACE")
        (Whitespace " ")
        (LParen "(")
        (AliasExpression
          (BinaryExpression
            (Identifier "id")
            (Operator
              (Whitespace " ")
              (Star "*"))
            (NumberLiteral
              (Whitespace " ")
              (Number "2")))
          (Whitespace " ")
          (KeywordAs "AS")
          (Whitespace " ")
          (Identifier "id"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
