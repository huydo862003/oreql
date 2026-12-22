use super::*;

#[test]
fn tsql__select__changetable_changes__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT * FROM CHANGETABLE(CHANGES dbo.t, 0) AS ct",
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
          (KeywordChangetable "CHANGETABLE")
          (LParen "(")
          (Identifier "CHANGES")
          (DotExpression
            (Whitespace " ")
            (Identifier "dbo")
            (Dot ".")
            (Identifier "t"))
          (Comma ",")
          (NumberLiteral
            (Whitespace " ")
            (Number "0"))
          (RParen ")"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "ct")))))"#
  );
}
