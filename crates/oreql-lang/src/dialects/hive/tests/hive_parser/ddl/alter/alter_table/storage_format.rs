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
  (AlterSetLocationClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordLocation "LOCATION")
    (StringLiteral
      (Whitespace " ")
      (String "'/data/path'"))))"#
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
  (AlterSetFileformatClause
    (Whitespace " ")
    (KeywordSet "SET")
    (Whitespace " ")
    (KeywordFileformat "FILEFORMAT")
    (Whitespace " ")
    (Identifier "PARQUET")))"#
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
  (AlterNotSkewedClause
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordSkewed "SKEWED")))"#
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
  (AlterNotSkewedClause
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordStored "STORED")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (KeywordDirectories "DIRECTORIES")))"#
  );
}
