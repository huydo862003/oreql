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
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t"))
  (TsqlAlterWithCheckClause
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordNocheck "NOCHECK")
    (Whitespace " ")
    (KeywordAdd "ADD")
    (AlterTableAddConstraintClause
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
          (Identifier "uid"))
        (RParen ")")
        (ReferencesConstraint
          (Whitespace " ")
          (KeywordReferences "REFERENCES")
          (DotExpression
            (Whitespace " ")
            (Identifier "dbo")
            (Dot ".")
            (Identifier "users"))
          (LParen "(")
          (OrderedExpression
            (Identifier "id"))
          (RParen ")"))))))"#
  );
}
