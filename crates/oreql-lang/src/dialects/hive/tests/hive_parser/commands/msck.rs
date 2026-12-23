use super::*;

#[test]
fn hive__msck_repair__basic__should_parse() {
  assert_tree!(
    HiveDialect,
    "MSCK REPAIR TABLE t",
    r#"(MsckRepairStatement
  (KeywordMsck "MSCK")
  (Whitespace " ")
  (KeywordRepair "REPAIR")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn hive__msck_repair__add_partitions__should_parse() {
  assert_tree!(
    HiveDialect,
    "MSCK REPAIR TABLE t ADD PARTITIONS",
    r#"(MsckRepairStatement
  (KeywordMsck "MSCK")
  (Whitespace " ")
  (KeywordRepair "REPAIR")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAdd "ADD")
  (Whitespace " ")
  (KeywordPartitions "PARTITIONS"))"#
  );
}
