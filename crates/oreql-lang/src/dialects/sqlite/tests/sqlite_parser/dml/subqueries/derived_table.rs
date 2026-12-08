use super::*;

/// Derived table subquery in FROM clause with alias
#[test]
fn derived_table() {
  assert_tree!(
    SqliteDialect,
    "SELECT * FROM (SELECT 1) AS sub",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (StarExpression
      (Whitespace " ")
      (Star "*")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableAliasExpression
      (SubqueryExpression
        (Whitespace " ")
        (LParen "(")
        (SelectStatement
          (SelectClause
            (KeywordSelect "SELECT")
            (NumberLiteral
              (Whitespace " ")
              (Number "1"))))
        (RParen ")"))
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (Identifier "sub"))))"#
  );
}
