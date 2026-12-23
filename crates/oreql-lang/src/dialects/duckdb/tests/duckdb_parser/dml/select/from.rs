use super::*;

#[test]
fn duckdb__select__from_unnest__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM unnest([1,2,3]) AS t(v)",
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
        (UnnestExpression
          (Whitespace " ")
          (KeywordUnnest "unnest")
          (LParen "(")
          (ArrayExpression
            (LBracket "[")
            (NumberLiteral
              (Number "1"))
            (Comma ",")
            (NumberLiteral
              (Number "2"))
            (Comma ",")
            (NumberLiteral
              (Number "3"))
            (RBracket "]"))
          (RParen ")"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "t")
        (LParen "(")
        (Identifier "v")
        (RParen ")")))))"#
  );
}

#[test]
fn duckdb__select__from_values__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM (VALUES (1, 2)) AS t(a, b)",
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
        (SubqueryExpression
          (Whitespace " ")
          (LParen "(")
          (SelectStatement
            (ValuesClause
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
                (RParen ")"))))
          (RParen ")"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "t")
        (LParen "(")
        (Identifier "a")
        (Comma ",")
        (Whitespace " ")
        (Identifier "b")
        (RParen ")")))))"#
  );
}

#[test]
fn duckdb__select__comma_join__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM a, b WHERE a.id = b.id",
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
      (Identifier "a"))
    (Comma ",")
    (TableExpression
      (Whitespace " ")
      (Identifier "b")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "a")
        (Dot ".")
        (Identifier "id"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (DotExpression
        (Whitespace " ")
        (Identifier "b")
        (Dot ".")
        (Identifier "id")))))"#
  );
}

#[test]
fn duckdb__select__from_table_function__range__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM range(10)",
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
      (CallExpression
        (Whitespace " ")
        (KeywordRange "range")
        (LParen "(")
        (NumberLiteral
          (Number "10"))
        (RParen ")")))))"#
  );
}

#[test]
fn duckdb__select__from_table_function__read_csv__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM read_csv('file.csv')",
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
      (CallExpression
        (Whitespace " ")
        (Identifier "read_csv")
        (LParen "(")
        (StringLiteral
          (String "'file.csv'"))
        (RParen ")")))))"#
  );
}
