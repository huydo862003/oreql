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
  (TypeReference
    (Whitespace " ")
    (Identifier "mytype"))
  (Whitespace " ")
  (KeywordRename "RENAME")
  (Whitespace " ")
  (KeywordTo "TO")
  (TableReference
    (Whitespace " ")
    (Identifier "newtype")))"#
  );
}
