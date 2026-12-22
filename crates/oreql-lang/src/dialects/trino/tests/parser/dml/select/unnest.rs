use super::*;

/// Trino UNNEST(array) AS alias in FROM clause
#[test]
fn trino__select__unnest_from__should_parse() {
  assert_tree!(
    TrinoDialect,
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
