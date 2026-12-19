use super::*;

#[test]
fn tsql__create_table__fk_on_delete_cascade__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE TABLE emp (dept_id INT FOREIGN KEY REFERENCES dept (id) ON DELETE CASCADE)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "emp"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "dept_id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (ForeignKeyConstraint
      (Whitespace " ")
      (KeywordForeignKey "FOREIGN KEY")
      (ReferencesConstraint
        (Whitespace " ")
        (KeywordReferences "REFERENCES")
        (TableReference
          (Whitespace " ")
          (Identifier "dept"))
        (Whitespace " ")
        (LParen "(")
        (OrderedExpression
          (ColumnReference
            (Identifier "id")))
        (RParen ")")
        (OnDeleteAction
          (Whitespace " ")
          (KeywordOn "ON")
          (Whitespace " ")
          (KeywordDelete "DELETE")
          (Whitespace " ")
          (KeywordCascade "CASCADE")))))
  (RParen ")"))"#
  );
}
