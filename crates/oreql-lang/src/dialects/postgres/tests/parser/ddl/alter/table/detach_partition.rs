use super::*;

/// DETACH PARTITION: detach a partition from a partitioned table
#[test]
fn postgres__alter_table__detach_partition__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t DETACH PARTITION child_part",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableDetachPartitionClause
    (Whitespace " ")
    (KeywordDetach "DETACH")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (Whitespace " ")
    (Identifier "child_part")))"#
  );
}

/// DETACH PARTITION CONCURRENTLY: non-blocking detach
#[test]
fn postgres__alter_table__detach_partition_concurrently__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t DETACH PARTITION child_part CONCURRENTLY",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableDetachPartitionClause
    (Whitespace " ")
    (KeywordDetach "DETACH")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (Whitespace " ")
    (Identifier "child_part")
    (Whitespace " ")
    (KeywordConcurrently "CONCURRENTLY")))"#
  );
}
