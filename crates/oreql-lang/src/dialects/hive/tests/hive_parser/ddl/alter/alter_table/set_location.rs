use super::*;

#[test]
fn hive__alter_table__set_location__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t SET LOCATION '/data/path'",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordLocation "LOCATION")
  (StringLiteral
    (Whitespace " ")
    (String "'/data/path'")))"#
  );
}

#[test]
fn hive__alter_table__set_fileformat__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t SET FILEFORMAT PARQUET",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordFileformat "FILEFORMAT")
  (Whitespace " ")
  (Identifier "PARQUET"))"#
  );
}

#[test]
fn hive__alter_table__set_serde__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t SET SERDE 'org.apache.hadoop.hive.serde2.lazy.LazySimpleSerDe'",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordSerde "SERDE")
  (StringLiteral
    (Whitespace " ")
    (String "'org.apache.hadoop.hive.serde2.lazy.LazySimpleSerDe'")))"#
  );
}

#[test]
fn hive__alter_table__set_serde_with_serdeproperties__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t SET SERDE 'org.example.Serde' WITH SERDEPROPERTIES ('key'='value')",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordSerde "SERDE")
  (StringLiteral
    (Whitespace " ")
    (String "'org.example.Serde'"))
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (KeywordSerdeproperties "SERDEPROPERTIES")
  (ParenExpression
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (StringLiteral
        (String "'key'"))
      (Operator
        (Eq "="))
      (StringLiteral
        (String "'value'")))
    (RParen ")")))"#
  );
}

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
  (Whitespace " ")
  (KeywordTouch "TOUCH"))"#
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
    (RParen ")")))"#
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
    (RParen ")")))"#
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
    (RParen ")")))"#
  );
}

#[test]
fn hive__alter_table__enable_no_drop__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t ENABLE NO_DROP",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordEnable "ENABLE")
  (Whitespace " ")
  (Identifier "NO_DROP"))"#
  );
}

#[test]
fn hive__alter_table__enable_no_drop_cascade__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t ENABLE NO_DROP CASCADE",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordEnable "ENABLE")
  (Whitespace " ")
  (Identifier "NO_DROP")
  (Whitespace " ")
  (KeywordCascade "CASCADE"))"#
  );
}

#[test]
fn hive__alter_table__disable_no_drop__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t DISABLE NO_DROP",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordDisable "DISABLE")
  (Whitespace " ")
  (Identifier "NO_DROP"))"#
  );
}

#[test]
fn hive__alter_table__enable_offline__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t ENABLE OFFLINE",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordEnable "ENABLE")
  (Whitespace " ")
  (Identifier "OFFLINE"))"#
  );
}

#[test]
fn hive__alter_table__compact__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t COMPACT 'major'",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordCompact "COMPACT")
  (StringLiteral
    (Whitespace " ")
    (String "'major'")))"#
  );
}

#[test]
fn hive__alter_table__clustered_by__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t CLUSTERED BY (id) INTO 8 BUCKETS",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (ClusteredByProperty
    (Whitespace " ")
    (KeywordClusteredBy "CLUSTERED BY")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (RParen ")")
    (Whitespace " ")
    (KeywordInto "INTO")
    (NumberLiteral
      (Whitespace " ")
      (Number "8"))
    (Whitespace " ")
    (KeywordBuckets "BUCKETS")))"#
  );
}

#[test]
fn hive__alter_table__not_skewed__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t NOT SKEWED",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordSkewed "SKEWED"))"#
  );
}

#[test]
fn hive__alter_table__not_stored_as_directories__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t NOT STORED AS DIRECTORIES",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordStored "STORED")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordDirectories "DIRECTORIES"))"#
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
  (Identifier "other"))"#
  );
}

#[test]
fn hive__alter_table__set_serdeproperties__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t SET SERDEPROPERTIES ('key'='value')",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordSerdeproperties "SERDEPROPERTIES")
  (ParenExpression
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (StringLiteral
        (String "'key'"))
      (Operator
        (Eq "="))
      (StringLiteral
        (String "'value'")))
    (RParen ")")))"#
  );
}
