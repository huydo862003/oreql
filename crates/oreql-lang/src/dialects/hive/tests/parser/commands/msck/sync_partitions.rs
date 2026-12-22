use super::*;

#[test]
fn hive__msck_repair__sync_partitions__should_parse() {
  assert_tree!(
    HiveDialect,
    "MSCK REPAIR TABLE t SYNC PARTITIONS",
    r#"(MsckRepairStatement
  (KeywordMsck "MSCK")
  (Whitespace " ")
  (KeywordRepair "REPAIR")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordSync "SYNC")
  (Whitespace " ")
  (KeywordPartitions "PARTITIONS"))"#
  );
}
