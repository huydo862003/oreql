use super::*;

/// Hive `ALTER TABLE ... ADD IF NOT EXISTS PARTITION (col = val)`
#[test]
fn hive__alter_table__add_partition__if_not_exists__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t ADD IF NOT EXISTS PARTITION (year = 2024)",
    "(AlterTableStatement\n  (KeywordAlter \"ALTER\")\n  (Whitespace \" \")\n  (KeywordTable \"TABLE\")\n  (Whitespace \" \")\n  (Identifier \"t\")\n  (AddPartitionClause\n    (Whitespace \" \")\n    (KeywordAdd \"ADD\")\n    (IfNotExistsClause\n      (Whitespace \" \")\n      (KeywordIf \"IF\")\n      (Whitespace \" \")\n      (KeywordNot \"NOT\")\n      (Whitespace \" \")\n      (KeywordExists \"EXISTS\"))\n    (Whitespace \" \")\n    (KeywordPartition \"PARTITION\")\n    (ParenExpression\n      (Whitespace \" \")\n      (LParen \"(\")\n      (BinaryExpression\n        (Identifier \"year\")\n        (Operator\n          (Whitespace \" \")\n          (Eq \"=\"))\n        (NumberLiteral\n          (Whitespace \" \")\n          (Number \"2024\")))\n      (RParen \")\"))))"
  );
}

/// Hive `ALTER TABLE ... ADD PARTITION (col = val, ...)`
#[test]
fn hive__alter_table__add_partition__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE sales ADD PARTITION (year = 2024, month = 1)",
    "(AlterTableStatement\n  (KeywordAlter \"ALTER\")\n  (Whitespace \" \")\n  (KeywordTable \"TABLE\")\n  (Whitespace \" \")\n  (Identifier \"sales\")\n  (AddPartitionClause\n    (Whitespace \" \")\n    (KeywordAdd \"ADD\")\n    (Whitespace \" \")\n    (KeywordPartition \"PARTITION\")\n    (TupleExpression\n      (Whitespace \" \")\n      (LParen \"(\")\n      (BinaryExpression\n        (Identifier \"year\")\n        (Operator\n          (Whitespace \" \")\n          (Eq \"=\"))\n        (NumberLiteral\n          (Whitespace \" \")\n          (Number \"2024\")))\n      (Comma \",\")\n      (BinaryExpression\n        (Whitespace \" \")\n        (Identifier \"month\")\n        (Operator\n          (Whitespace \" \")\n          (Eq \"=\"))\n        (NumberLiteral\n          (Whitespace \" \")\n          (Number \"1\")))\n      (RParen \")\"))))"
  );
}
