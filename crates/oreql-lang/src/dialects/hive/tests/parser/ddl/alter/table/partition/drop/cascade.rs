use super::*;

/// Hive `ALTER TABLE ... DROP PARTITION (col = val) CASCADE`
#[test]
fn hive__alter_table__drop_partition__cascade__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE sales DROP PARTITION (year = 2023) CASCADE",
    "(AlterTableStatement\n  (KeywordAlter \"ALTER\")\n  (Whitespace \" \")\n  (KeywordTable \"TABLE\")\n  (Whitespace \" \")\n  (Identifier \"sales\")\n  (DropPartitionClause\n    (Whitespace \" \")\n    (KeywordDrop \"DROP\")\n    (Whitespace \" \")\n    (KeywordPartition \"PARTITION\")\n    (ParenExpression\n      (Whitespace \" \")\n      (LParen \"(\")\n      (BinaryExpression\n        (Identifier \"year\")\n        (Operator\n          (Whitespace \" \")\n          (Eq \"=\"))\n        (NumberLiteral\n          (Whitespace \" \")\n          (Number \"2023\")))\n      (RParen \")\"))\n    (DropBehaviorClause\n      (Whitespace \" \")\n      (KeywordCascade \"CASCADE\"))))"
  );
}
