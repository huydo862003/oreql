use super::*;

/// Hive `ALTER TABLE ... DROP IF EXISTS PARTITION (col = val)`
#[test]
fn hive__alter_table__drop_partition__if_exists__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t DROP IF EXISTS PARTITION (year = 2023)",
    "(AlterTableStatement\n  (KeywordAlter \"ALTER\")\n  (Whitespace \" \")\n  (KeywordTable \"TABLE\")\n  (Whitespace \" \")\n  (Identifier \"t\")\n  (DropPartitionClause\n    (Whitespace \" \")\n    (KeywordDrop \"DROP\")\n    (IfExistsClause\n      (Whitespace \" \")\n      (KeywordIf \"IF\")\n      (Whitespace \" \")\n      (KeywordExists \"EXISTS\"))\n    (Whitespace \" \")\n    (KeywordPartition \"PARTITION\")\n    (ParenExpression\n      (Whitespace \" \")\n      (LParen \"(\")\n      (BinaryExpression\n        (Identifier \"year\")\n        (Operator\n          (Whitespace \" \")\n          (Eq \"=\"))\n        (NumberLiteral\n          (Whitespace \" \")\n          (Number \"2023\")))\n      (RParen \")\"))))"
  );
}
