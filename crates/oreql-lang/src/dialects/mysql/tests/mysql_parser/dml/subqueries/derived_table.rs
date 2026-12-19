use super::*;

/// Derived table (subquery in FROM)
#[test]
fn mysql__subquery__derived_table__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT d.x FROM (SELECT a AS x FROM t) AS d",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "d")
      (Dot ".")
      (Identifier "x")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (SubqueryExpression
          (Whitespace " ")
          (LParen "(")
          (SelectStatement
            (SelectClause
              (KeywordSelect "SELECT")
              (AliasExpression
                (ColumnReference
                  (Whitespace " ")
                  (Identifier "a"))
                (Whitespace " ")
                (KeywordAs "AS")
                (Whitespace " ")
                (Identifier "x")))
            (FromClause
              (Whitespace " ")
              (KeywordFrom "FROM")
              (TableExpression
                (TableReference
                  (Whitespace " ")
                  (Identifier "t")))))
          (RParen ")"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "d")))))"#
  );
}
