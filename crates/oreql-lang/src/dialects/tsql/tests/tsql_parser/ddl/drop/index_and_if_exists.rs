use super::*;

#[test]
fn tsql__drop_table__if_exists__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DROP TABLE IF EXISTS dbo.t",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t")))"#
  );
}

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
  (TableReference
    (Whitespace " ")
    (Identifier "ix_users_email"))
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "users")))"#
  );
}
