use super::*;

#[test]
fn tsql__select__freetexttable__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT * FROM FREETEXTTABLE(dbo.docs, body, 'database engine', 10)",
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
        (Identifier "FREETEXTTABLE")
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
          (String "'database engine'"))
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "10"))
        (RParen ")")))))"#
  );
}
