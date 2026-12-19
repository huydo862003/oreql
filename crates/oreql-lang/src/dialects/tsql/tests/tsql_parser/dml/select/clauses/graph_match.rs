use super::*;

#[test]
fn tsql__select__graph_match__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT p.name FROM Person AS p, friend AS f, Person AS p2 WHERE MATCH(p-(f)->p2)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "p")
      (Dot ".")
      (Identifier "name")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (TableReference
          (Whitespace " ")
          (Identifier "Person"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "p")))
    (Comma ",")
    (TableExpression
      (TableAliasExpression
        (TableReference
          (Whitespace " ")
          (Identifier "friend"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "f")))
    (Comma ",")
    (TableExpression
      (TableAliasExpression
        (TableReference
          (Whitespace " ")
          (Identifier "Person"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "p2"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (MatchExpression
      (Whitespace " ")
      (KeywordMatch "MATCH")
      (LParen "(")
      (Identifier "p")
      (Minus "-")
      (LParen "(")
      (Identifier "f")
      (RParen ")")
      (Arrow "->")
      (Identifier "p2")
      (RParen ")"))))"#
  );
}
