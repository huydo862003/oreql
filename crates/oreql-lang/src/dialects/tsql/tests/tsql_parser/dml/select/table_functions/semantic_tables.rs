use super::*;

#[test]
fn tsql__select__semantickeyphrasetable__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT * FROM SEMANTICKEYPHRASETABLE(dbo.docs, body)",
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
        (Identifier "SEMANTICKEYPHRASETABLE")
        (LParen "(")
        (DotExpression
          (Identifier "dbo")
          (Dot ".")
          (Identifier "docs"))
        (Comma ",")
        (Whitespace " ")
        (Identifier "body")
        (RParen ")")))))"#
  );
}

#[test]
fn tsql__select__semanticsimilaritytable__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT * FROM SEMANTICSIMILARITYTABLE(dbo.docs, body, 1)",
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
        (Identifier "SEMANTICSIMILARITYTABLE")
        (LParen "(")
        (DotExpression
          (Identifier "dbo")
          (Dot ".")
          (Identifier "docs"))
        (Comma ",")
        (Whitespace " ")
        (Identifier "body")
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))
        (RParen ")")))))"#
  );
}
