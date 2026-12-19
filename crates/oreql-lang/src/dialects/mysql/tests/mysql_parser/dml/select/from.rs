use super::*;

/// SELECT from a table with alias
#[test]
fn mysql__select_statement__with_aliased_table_in_from__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT t.a FROM t AS alias",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "t")
      (Dot ".")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (TableReference
          (Whitespace " ")
          (Identifier "t"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "alias")))))"#
  );
}

/// SELECT from a subquery in FROM clause
#[test]
fn mysql__select_statement__with_subquery_in_from__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT a FROM (SELECT a FROM t) AS sub",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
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
              (ColumnReference
                (Whitespace " ")
                (Identifier "a")))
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
        (Identifier "sub")))))"#
  );
}
