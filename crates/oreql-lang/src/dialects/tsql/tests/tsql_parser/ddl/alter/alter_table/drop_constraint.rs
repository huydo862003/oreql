use super::*;

#[test]
fn tsql__alter_table__drop_constraint__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE dbo.t DROP CONSTRAINT fk_t_user",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t"))
  (AlterTableDropConstraintClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "fk_t_user")))"#
  );
}

#[test]
fn tsql__alter_table__drop_constraint_if_exists__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER TABLE dbo.t DROP CONSTRAINT IF EXISTS df_status",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t"))
  (AlterTableDropConstraintClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (IfExistsClause
      (Whitespace " ")
      (KeywordIf "IF")
      (Whitespace " ")
      (KeywordExists "EXISTS"))
    (Whitespace " ")
    (Identifier "df_status")))"#
  );
}
