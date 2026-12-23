use super::*;

#[test]
fn duckdb__create_macro__table__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE MACRO t_macro(x) AS TABLE SELECT * FROM t WHERE id = x",
    r#"(CreateMacroStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordMacro "MACRO")
  (Whitespace " ")
  (Identifier "t_macro")
  (LParen "(")
  (Identifier "x")
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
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
    (WhereClause
      (Whitespace " ")
      (KeywordWhere "WHERE")
      (BinaryExpression
        (Whitespace " ")
        (Identifier "id")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (Whitespace " ")
        (Identifier "x")))))"#
  );
}
