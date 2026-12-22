use super::*;

#[test]
fn hive__alter_table__change_column__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t CHANGE COLUMN old_name new_name STRING",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (  (Identifier "t"
  (Whitespace " ")
  (KeywordChange "CHANGE")
  (Whitespace " ")
  (KeywordColumn "COLUMN")
  (Whitespace " ")
  (Identifier "old_name")
  (Whitespace " ")
  (Identifier "new_name")
  (DataType
    (Whitespace " ")
    (KeywordText "STRING")))"#
  );
}

#[test]
fn hive__alter_table__replace_columns__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t REPLACE COLUMNS (id INT, name STRING)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (  (Identifier "t"
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordColumn "COLUMNS")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "name")
    (DataType
      (Whitespace " ")
      (KeywordText "STRING")))
  (RParen ")"))"#
  );
}

#[test]
fn hive__alter_table__set_tblproperties__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t SET TBLPROPERTIES ('transactional'='true')",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (  (Identifier "t"
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordTblproperties "TBLPROPERTIES")
  (ParenExpression
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (StringLiteral
        (String "'transactional'"))
      (Operator
        (Eq "="))
      (StringLiteral
        (String "'true'")))
    (RParen ")")))"#
  );
}

#[test]
fn hive__alter_table__rename__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t RENAME TO t2",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (  (Identifier "t"
  (Whitespace " ")
  (KeywordRename "RENAME")
  (Whitespace " ")
  (KeywordTo "TO")
  (  (Identifier "t2")"#
  );
}

#[test]
fn hive__alter_table__add_partition__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t ADD PARTITION (dt='2024-01-01')",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (  (Identifier "t"
  (AddPartitionClause
    (Whitespace " ")
    (KeywordAdd "ADD")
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
fn hive__alter_table__drop_partition__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t DROP PARTITION (dt='2024-01-01')",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (  (Identifier "t"
  (DropPartitionClause
    (Whitespace " ")
    (KeywordDrop "DROP")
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
fn hive__alter_table__add_columns__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t ADD COLUMNS (score DOUBLE)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (  (Identifier "t"
  (Whitespace " ")
  (KeywordAdd "ADD")
  (Whitespace " ")
  (KeywordColumn "COLUMNS")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "score")
    (DataType
      (Whitespace " ")
      (KeywordDouble "DOUBLE")))
  (RParen ")"))"#
  );
}
