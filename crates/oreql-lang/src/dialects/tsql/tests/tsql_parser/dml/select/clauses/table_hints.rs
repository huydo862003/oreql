use super::*;

#[test]
fn tsql__select__with_nolock__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT * FROM t WITH (NOLOCK)",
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
      (TableWithExpression
        (Whitespace " ")
        (Identifier "t")
        (WithProperty
          (Whitespace " ")
          (KeywordWith "WITH")
          (Whitespace " ")
          (LParen "(")
          (Identifier "NOLOCK")
          (RParen ")"))))))"#
  );
}
