use super::*;

/// BigQuery SELECT FROM UNNEST(GENERATE_ARRAY(...)) inline array table
#[test]
fn bigquery__select__unnest_generate_array__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT * FROM UNNEST(GENERATE_ARRAY(1, 10)) AS n",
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
          (KeywordUnnest "UNNEST")
          (LParen "(")
          (CallExpression
            (Identifier "GENERATE_ARRAY")
            (LParen "(")
            (NumberLiteral
              (Number "1"))
            (Comma ",")
            (NumberLiteral
              (Whitespace " ")
              (Number "10"))
            (RParen ")"))
          (RParen ")"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "n")))))"#
  );
}

/// BigQuery UNNEST(array_col) AS alias in FROM clause
#[test]
fn bigquery__select__unnest_from__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT x FROM UNNEST(arr) AS x",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "x")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (UnnestExpression
          (Whitespace " ")
          (KeywordUnnest "UNNEST")
          (LParen "(")
          (Identifier "arr")
          (RParen ")"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "x")))))"#
  );
}
