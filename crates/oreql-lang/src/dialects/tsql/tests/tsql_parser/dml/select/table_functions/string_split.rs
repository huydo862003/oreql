use super::*;

#[test]
fn tsql__select__string_split__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT value FROM STRING_SPLIT('a,b,c', ',')",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (KeywordValue "value")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (CallExpression
        (Whitespace " ")
        (Identifier "STRING_SPLIT")
        (LParen "(")
        (StringLiteral
          (String "'a,b,c'"))
        (Comma ",")
        (StringLiteral
          (Whitespace " ")
          (String "','"))
        (RParen ")")))))"#
  );
}
