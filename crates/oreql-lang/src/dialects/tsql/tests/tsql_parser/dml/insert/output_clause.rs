use super::*;

#[test]
fn tsql__insert__output_clause__should_parse() {
  assert_tree!(
    TsqlDialect,
    "INSERT INTO t (a) OUTPUT INSERTED.a VALUES (1)",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableReference
      (Whitespace " ")
      (Identifier "t"))
    (Whitespace " ")
    (LParen "(")
    (ColumnReference
      (Identifier "a"))
    (RParen ")"))
  (OutputClause
    (Whitespace " ")
    (KeywordOutput "OUTPUT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "INSERTED")
      (Dot ".")
      (Identifier "a")))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (RParen ")"))))"#
  );
}
