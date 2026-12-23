use super::*;

#[test]
fn hive__alter_table__touch__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t TOUCH",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTouchClause
    (Whitespace " ")
    (KeywordTouch "TOUCH")))"#
  );
}

#[test]
fn hive__alter_table__touch_partition__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t TOUCH PARTITION (dt='2024-01-01')",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTouchClause
    (Whitespace " ")
    (KeywordTouch "TOUCH")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (Identifier "dt")
        (Operator
          (Eq "="))
        (StringLiteral
          (String "'2024-01-01'")))
      (RParen ")"))))"#
  );
}

#[test]
fn hive__alter_table__archive_partition__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t ARCHIVE PARTITION (dt='2024-01-01')",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterArchiveClause
    (Whitespace " ")
    (KeywordArchive "ARCHIVE")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (Identifier "dt")
        (Operator
          (Eq "="))
        (StringLiteral
          (String "'2024-01-01'")))
      (RParen ")"))))"#
  );
}

#[test]
fn hive__alter_table__unarchive_partition__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t UNARCHIVE PARTITION (dt='2024-01-01')",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterUnarchiveClause
    (Whitespace " ")
    (KeywordUnarchive "UNARCHIVE")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (Identifier "dt")
        (Operator
          (Eq "="))
        (StringLiteral
          (String "'2024-01-01'")))
      (RParen ")"))))"#
  );
}

#[test]
fn hive__alter_table__exchange_partition__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t EXCHANGE PARTITION (dt='2024-01-01') WITH TABLE other",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterExchangePartitionClause
    (Whitespace " ")
    (KeywordExchange "EXCHANGE")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (Identifier "dt")
        (Operator
          (Eq "="))
        (StringLiteral
          (String "'2024-01-01'")))
      (RParen ")"))
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordTable "TABLE")
    (Whitespace " ")
    (Identifier "other")))"#
  );
}
