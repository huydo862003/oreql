use super::*;

#[test]
fn hive__msck_repair__drop_partitions__should_parse() {
  assert_tree!(
    HiveDialect,
    "MSCK REPAIR TABLE t DROP PARTITIONS",
    r#"(MsckRepairStatement
  (KeywordMsck "MSCK")
  (Whitespace " ")
  (KeywordRepair "REPAIR")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordPartitions "PARTITIONS"))"#
  );
}
