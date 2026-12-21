use super::*;

#[test]
fn tsql__select__option_query_hints__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT * FROM t OPTION (MAXDOP 4, RECOMPILE)",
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
      (Number "4"))
    (Comma ",")
    (Whitespace " ")
    (Identifier "RECOMPILE")
    (RParen ")")))"#
  );
}
