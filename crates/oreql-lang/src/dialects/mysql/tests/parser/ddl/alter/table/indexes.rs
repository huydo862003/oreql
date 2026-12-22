use super::*;

/// MySQL ALTER TABLE ... ADD INDEX idx (col)
#[test]
fn mysql__alter_table__add_index__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t ADD INDEX idx (col)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (MysqlAlterAddIndexClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordIndex "INDEX")
    (Whitespace " ")
    (Identifier "idx")
    (Whitespace " ")
    (LParen "(")
    (Identifier "col")
    (RParen ")")))"#
  );
}

/// MySQL ALTER TABLE ... ADD UNIQUE INDEX idx (col)
#[test]
fn mysql__alter_table__add_unique_index__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t ADD UNIQUE INDEX idx (col)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (MysqlAlterAddIndexClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordUnique "UNIQUE")
    (Whitespace " ")
    (KeywordIndex "INDEX")
    (Whitespace " ")
    (Identifier "idx")
    (Whitespace " ")
    (LParen "(")
    (Identifier "col")
    (RParen ")")))"#
  );
}

/// MySQL ALTER TABLE ... DROP INDEX idx
#[test]
fn mysql__alter_table__drop_index__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t DROP INDEX idx",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (MysqlAlterDropIndexClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordIndex "INDEX")
    (Whitespace " ")
    (Identifier "idx")))"#
  );
}

/// MySQL ALTER TABLE ADD FULLTEXT INDEX ft_idx (col)
#[test]
fn mysql__alter_table__add_fulltext_index__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t ADD FULLTEXT INDEX ft_idx (col)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (MysqlAlterAddIndexClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordFulltext "FULLTEXT")
    (Whitespace " ")
    (KeywordIndex "INDEX")
    (Whitespace " ")
    (Identifier "ft_idx")
    (Whitespace " ")
    (LParen "(")
    (Identifier "col")
    (RParen ")")))"#
  );
}

/// MySQL DROP INDEX idx ON t
#[test]
fn mysql__drop_index__on_table__should_parse() {
  assert_tree!(
    MysqlDialect,
    "DROP INDEX idx ON t",
    r#"(DropIndexStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
