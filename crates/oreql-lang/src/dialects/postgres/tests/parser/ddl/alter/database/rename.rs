use super::*;

#[test]
fn postgres__alter_database__rename__quoted__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER DATABASE \"old_db\" RENAME TO \"new_db\"",
    r#"(AlterDatabaseStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "\"old_db\"")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "\"new_db\"")))"#
  );
}

#[test]
fn postgres__alter_database__rename__with_connection_limit__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER DATABASE mydb CONNECTION LIMIT 10",
    r#"(ErrorNode
  (Whitespace " ")
  (Identifier "CONNECTION")
  (Whitespace " ")
  (KeywordLimit "LIMIT")
  (Whitespace " ")
  (Number "10"))"#
  );
}
