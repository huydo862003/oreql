use super::*;

#[test]
fn postgres__alter_type__rename__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TYPE mytype RENAME TO newtype",
    r#"(AlterTypeStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "mytype")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "newtype")))"#
  );
}
