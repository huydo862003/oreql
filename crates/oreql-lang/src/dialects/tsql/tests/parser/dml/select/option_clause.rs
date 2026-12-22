use super::*;

/// T-SQL SELECT ... OPTION (MAXDOP 1) query hint
#[test]
fn tsql__select__option_maxdop__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT * FROM t OPTION (MAXDOP 1)",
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
      (Whitespace " ")
      (Identifier "t")))
  (OptionClause
    (Whitespace " ")
    (KeywordOption "OPTION")
    (Whitespace " ")
    (LParen "(")
    (Identifier "MAXDOP")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (RParen ")")))"#
  );
}
