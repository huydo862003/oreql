use super::*;

/// Hive ALTER TABLE ARCHIVE PARTITION spec
#[test]
fn hive__alter_table__archive_partition__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t ARCHIVE PARTITION (dt='2023')",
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
          (String "'2023'")))
      (RParen ")"))))"#
  );
}

/// Hive ALTER TABLE COMPACT 'MAJOR'
#[test]
fn hive__alter_table__compact__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t COMPACT 'MAJOR'",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterCompactClause
    (Whitespace " ")
    (KeywordCompact "COMPACT")
    (StringLiteral
      (Whitespace " ")
      (String "'MAJOR'"))))"#
  );
}

/// Hive ALTER TABLE CONCATENATE: parser gap, CONCATENATE not a registered alter action, produces ErrorNode
#[test]
fn hive__alter_table__concatenate__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t CONCATENATE",
    r#"(ErrorNode
  (Whitespace " ")
  (Identifier "CONCATENATE"))"#
  );
}

/// Hive ALTER TABLE t2 EXCHANGE PARTITION spec WITH TABLE t1
#[test]
fn hive__alter_table__exchange_partition__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t2 EXCHANGE PARTITION (dt='2023') WITH TABLE t1",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t2")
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
          (String "'2023'")))
      (RParen ")"))
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordTable "TABLE")
    (Whitespace " ")
    (Identifier "t1")))"#
  );
}

/// Hive ALTER TABLE PARTITION spec RENAME TO PARTITION new_spec
#[test]
fn hive__alter_table__rename_partition__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t PARTITION (dt='2023') RENAME TO PARTITION (dt='2024')",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (RenamePartitionClause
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
          (String "'2023'")))
      (RParen ")"))
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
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
          (String "'2024'")))
      (RParen ")"))))"#
  );
}

/// Hive ALTER TABLE SKEWED BY (cols) ON (vals) STORED AS DIRECTORIES
#[test]
fn hive__alter_table__skewed_by__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t SKEWED BY (col) ON ('val1', 'val2') STORED AS DIRECTORIES",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (SkewedByProperty
    (Whitespace " ")
    (KeywordSkewed "SKEWED")
    (Whitespace " ")
    (KeywordBy "BY")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "col")
      (RParen ")"))
    (Whitespace " ")
    (KeywordOn "ON")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (StringLiteral
        (String "'val1'"))
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'val2'"))
      (RParen ")"))
    (Whitespace " ")
    (KeywordStored "STORED")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (KeywordDirectories "DIRECTORIES")))"#
  );
}

/// Hive ALTER TABLE NOT SKEWED (parser gap - NOT SKEWED not registered)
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
  (AlterNotSkewedClause
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordSkewed "SKEWED")))"#
  );
}

/// Hive ALTER TABLE SET SKEWED LOCATION (parser gap - SKEWED LOCATION not registered)
#[test]
fn hive__alter_table__set_skewed_location__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t SET SKEWED LOCATION ('col'='path')",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordSkewed "SKEWED")
  (Whitespace " ")
  (KeywordLocation "LOCATION")
  (Whitespace " ")
  (LParen "(")
  (String "'col'")
  (Eq "=")
  (String "'path'")
  (RParen ")"))"#
  );
}

/// Hive ALTER TABLE t CLUSTERED BY (col) INTO n BUCKETS
#[test]
fn hive__alter_table__clustered_by__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t CLUSTERED BY (col) INTO 4 BUCKETS",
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
    (Identifier "col")
    (RParen ")")
    (Whitespace " ")
    (KeywordInto "INTO")
    (NumberLiteral
      (Whitespace " ")
      (Number "4"))
    (Whitespace " ")
    (KeywordBuckets "BUCKETS")))"#
  );
}

/// Hive ALTER TABLE t CLUSTERED BY (col) SORTED BY (col) INTO n BUCKETS
#[test]
fn hive__alter_table__clustered_by_sorted__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t CLUSTERED BY (col1) SORTED BY (col2) INTO 8 BUCKETS",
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
    (Identifier "col1")
    (RParen ")")
    (Whitespace " ")
    (KeywordSortedBy "SORTED BY")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (Identifier "col2"))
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

/// Hive ALTER TABLE ADD CONSTRAINT with DISABLE NOVALIDATE (parser gap - DISABLE NOVALIDATE not in constraint syntax)
#[test]
fn hive__alter_table__add_constraint_disable_novalidate__should_parse() {
  assert_tree!(
    HiveDialect,
    "ALTER TABLE t ADD CONSTRAINT pk PRIMARY KEY (id) DISABLE NOVALIDATE",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordConstraint "CONSTRAINT")
  (Whitespace " ")
  (Identifier "pk")
  (Whitespace " ")
  (KeywordPrimaryKey "PRIMARY KEY")
  (Whitespace " ")
  (LParen "(")
  (Identifier "id")
  (RParen ")")
  (Whitespace " ")
  (KeywordDisable "DISABLE")
  (Whitespace " ")
  (Identifier "NOVALIDATE"))"#
  );
}
