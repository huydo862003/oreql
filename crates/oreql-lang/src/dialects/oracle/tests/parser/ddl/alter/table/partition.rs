use super::*;

/// Oracle ALTER TABLE ... DROP PARTITION name
#[test]
fn oracle__alter_table__drop_partition__should_parse() {
  assert_tree!(
    OracleDialect,
    "ALTER TABLE t DROP PARTITION p1",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (OracleDropPartitionClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (Whitespace " ")
    (Identifier "p1")))"#
  );
}
