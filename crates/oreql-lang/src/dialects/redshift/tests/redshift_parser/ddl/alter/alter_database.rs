use super::*;

#[test]
fn redshift__alter_database__rename__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER DATABASE mydb RENAME TO newdb",
    r#"(AlterDatabaseStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "mydb")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "newdb")))"#
  );
}

#[test]
fn redshift__alter_database__owner_to__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER DATABASE mydb OWNER TO alice",
    r#"(AlterDatabaseStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "mydb")
  (AlterOwnerToClause
    (Whitespace " ")
    (KeywordOwner "OWNER")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "alice")))"#
  );
}

#[test]
fn redshift__alter_database__connection_limit__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER DATABASE mydb CONNECTION LIMIT 10",
    r#"(AlterDatabaseStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "mydb")
  (ConnectionLimitProperty
    (Whitespace " ")
    (KeywordConnection "CONNECTION")
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "10"))))"#
  );
}
