use super::*;

#[test]
fn tsql__select__openquery__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT * FROM OPENQUERY(LinkedSrv, 'SELECT 1')",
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
        (Identifier "OPENQUERY")
        (LParen "(")
        (Identifier "LinkedSrv")
        (Comma ",")
        (StringLiteral
          (Whitespace " ")
          (String "'SELECT 1'"))
        (RParen ")")))))"#
  );
}
