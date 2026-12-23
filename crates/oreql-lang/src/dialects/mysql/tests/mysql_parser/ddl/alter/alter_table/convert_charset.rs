use super::*;

#[test]
fn mysql__alter_table__convert_to_character_set__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t CONVERT TO CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (MysqlAlterConvertCharsetClause
    (Whitespace " ")
    (KeywordConvert "CONVERT")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (KeywordCharacterSet "CHARACTER SET")
    (Whitespace " ")
    (Identifier "utf8mb4")
    (Whitespace " ")
    (KeywordCollate "COLLATE")
    (Whitespace " ")
    (Identifier "utf8mb4_unicode_ci")))"#
  );
}
