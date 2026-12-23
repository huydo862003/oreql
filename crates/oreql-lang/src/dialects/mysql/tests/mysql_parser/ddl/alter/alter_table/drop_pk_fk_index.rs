use super::*;

#[test]
fn mysql__alter_table__drop_pk_fk_index__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t DROP PRIMARY KEY, DROP FOREIGN KEY fk_c, DROP INDEX idx_a",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (MysqlAlterDropPrimaryKeyClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordPrimaryKey "PRIMARY KEY"))
  (Comma ",")
  (MysqlAlterDropForeignKeyClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordForeignKey "FOREIGN KEY")
    (Whitespace " ")
    (Identifier "fk_c"))
  (Comma ",")
  (MysqlAlterDropIndexClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordIndex "INDEX")
    (Whitespace " ")
    (Identifier "idx_a")))"#
  );
}
