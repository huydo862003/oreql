use super::*;

#[test]
fn tsql__delete__output_deleted__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DELETE FROM t OUTPUT DELETED.id WHERE id = 1",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
  (OutputClause
    (Whitespace " ")
    (KeywordOutput "OUTPUT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "DELETED")
      (Dot ".")
      (Identifier "id")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "id")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}
