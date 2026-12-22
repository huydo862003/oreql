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
