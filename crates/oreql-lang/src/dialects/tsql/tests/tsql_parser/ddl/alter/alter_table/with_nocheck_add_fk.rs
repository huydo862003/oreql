use super::*;

#[test]
fn tsql__alter_table__with_nocheck_add_fk__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE dbo.t WITH NOCHECK ADD CONSTRAINT fk_t_u FOREIGN KEY (uid) REFERENCES dbo.users(id)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t"))
  (TsqlAlterTableAction
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordNocheck "NOCHECK")
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "fk_t_u")
    (ForeignKeyConstraint
      (Whitespace " ")
      (KeywordForeignKey "FOREIGN KEY")
      (Whitespace " ")
      (LParen "(")
      (OrderedExpression
        (ColumnReference
          (Identifier "uid")))
      (RParen ")")
      (ReferencesConstraint
        (Whitespace " ")
        (KeywordReferences "REFERENCES")
        (TableReference
          (Whitespace " ")
          (Identifier "dbo")
          (Dot ".")
          (Identifier "users"))
        (LParen "(")
        (OrderedExpression
          (ColumnReference
            (Identifier "id")))
        (RParen ")")))))"#
  );
}
