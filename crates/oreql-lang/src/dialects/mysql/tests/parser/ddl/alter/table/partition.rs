use super::*;

/// MySQL ALTER TABLE t ADD PARTITION (PARTITION p VALUES LESS THAN (n))
#[test]
fn mysql__alter_table__add_partition__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t ADD PARTITION (PARTITION p VALUES LESS THAN (100))",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (MysqlAlterAddPartitionClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (Whitespace " ")
    (LParen "(")
    (MysqlPartitionDefinition
      (KeywordPartition "PARTITION")
      (Whitespace " ")
      (Identifier "p")
      (Whitespace " ")
      (KeywordValues "VALUES")
      (Whitespace " ")
      (Identifier "LESS")
      (Whitespace " ")
      (Identifier "THAN")
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "100"))
      (RParen ")"))
    (RParen ")")))"#
  );
}

/// MySQL ALTER TABLE t DROP PARTITION name
#[test]
fn mysql__alter_table__drop_partition__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t DROP PARTITION p1",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (MysqlAlterDropPartitionClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (Whitespace " ")
    (Identifier "p1")))"#
  );
}

/// MySQL ALTER TABLE t TRUNCATE PARTITION name
#[test]
fn mysql__alter_table__truncate_partition__should_parse() {
  assert_tree!(
    MysqlDialect,
    "ALTER TABLE t TRUNCATE PARTITION p1",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (MysqlAlterTruncatePartitionClause
    (Whitespace " ")
    (KeywordTruncate "TRUNCATE")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (Whitespace " ")
    (Identifier "p1")))"#
  );
}
