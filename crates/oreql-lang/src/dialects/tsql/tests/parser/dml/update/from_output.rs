use super::*;

#[test]
fn tsql__update__output_from__should_parse() {
  assert_tree!(
    TsqlDialect,
    "UPDATE t SET a = 1 OUTPUT INSERTED.a FROM t",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableExpression
    (Whitespace " ")
    (Identifier "t"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))))
  (OutputClause
    (Whitespace " ")
    (KeywordOutput "OUTPUT")
    (DotExpression
      (Whitespace " ")
      (Identifier "INSERTED")
      (Dot ".")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn tsql__update__from_output__with_where__should_parse() {
  assert_tree!(
    TsqlDialect,
    "UPDATE t SET a = 1 OUTPUT INSERTED.a FROM t WHERE id > 0",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableExpression
    (Whitespace " ")
    (Identifier "t"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))))
  (OutputClause
    (Whitespace " ")
    (KeywordOutput "OUTPUT")
    (DotExpression
      (Whitespace " ")
      (Identifier "INSERTED")
      (Dot ".")
      (Identifier "a")))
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
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0")))))"#
  );
}
