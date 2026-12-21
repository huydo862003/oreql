use super::*;

#[test]
fn tsql__select__openrowset_bulk__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT * FROM OPENROWSET(BULK '/tmp/data.csv', SINGLE_CLOB) AS d",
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
        (CallExpression
          (Whitespace " ")
          (KeywordOpenrowset "OPENROWSET")
          (LParen "(")
          (KeywordBulk "BULK")
          (StringLiteral
            (Whitespace " ")
            (String "'/tmp/data.csv'"))
          (Comma ",")
          (Whitespace " ")
          (Identifier "SINGLE_CLOB")
          (RParen ")"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "d")))))"#
  );
}
