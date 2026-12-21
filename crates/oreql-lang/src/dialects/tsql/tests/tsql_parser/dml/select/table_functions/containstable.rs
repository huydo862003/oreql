use super::*;

#[test]
fn tsql__select__containstable__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT * FROM CONTAINSTABLE(dbo.docs, body, 'sql')",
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
        (Identifier "CONTAINSTABLE")
        (LParen "(")
        (DotExpression
          (Identifier "dbo")
          (Dot ".")
          (Identifier "docs"))
        (Comma ",")
        (Whitespace " ")
        (Identifier "body")
        (Comma ",")
        (StringLiteral
          (Whitespace " ")
          (String "'sql'"))
        (RParen ")")))))"#
  );
}
