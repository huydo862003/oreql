use super::*;

#[test]
fn tsql__drop_index__on_table__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DROP INDEX IF EXISTS ix_users_email ON dbo.users",
    r#"(DropIndexStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "ix_users_email")
  (Whitespace " ")
  (KeywordOn "ON")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "users")))"#
  );
}
