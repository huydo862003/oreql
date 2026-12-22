use super::*;

#[test]
fn postgres__alter_database__set_tablespace__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER DATABASE mydb SET TABLESPACE new_tblspc",
    r#"(AlterDatabaseStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "mydb")
  (AlterSetTablespaceClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordTablespace "TABLESPACE")
    (Whitespace " ")
    (Identifier "new_tblspc")))"#
  );
}

#[test]
fn postgres__alter_database__owner_to__current_user__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER DATABASE mydb OWNER TO CURRENT_USER",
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
    (KeywordCurrentUser "CURRENT_USER")))"#
  );
}
