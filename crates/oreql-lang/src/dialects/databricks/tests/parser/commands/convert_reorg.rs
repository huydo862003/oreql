use super::*;

/// Databricks CONVERT TO DELTA parquet path
#[test]
fn databricks__commands__convert_to_delta__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CONVERT TO DELTA parquet.`path/to/data`",
    r#"(ConvertToDeltaStatement
  (KeywordConvert "CONVERT")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (KeywordDelta "DELTA")
  (DotExpression
    (Whitespace " ")
    (Identifier "parquet")
    (Dot ".")
    (Identifier "`path/to/data`")))"#
  );
}

/// Databricks REORG TABLE t APPLY (PURGE)
#[test]
fn databricks__commands__reorg_table__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "REORG TABLE t APPLY (PURGE)",
    r#"(ReorgTableStatement
  (KeywordReorg "REORG")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordApply "APPLY")
  (ParenExpression
    (Whitespace " ")
    (LParen "(")
    (KeywordPurge "PURGE")
    (RParen ")")))"#
  );
}

/// Databricks GENERATE SYMLINK_FORMAT_MANIFEST FOR TABLE t
#[test]
fn databricks__commands__generate_manifest__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "GENERATE SYMLINK_FORMAT_MANIFEST FOR TABLE t",
    r#"(GenerateStatement
  (KeywordGenerate "GENERATE")
  (Whitespace " ")
  (Identifier "SYMLINK_FORMAT_MANIFEST")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// Databricks FSCK REPAIR TABLE t
#[test]
fn databricks__commands__fsck_repair_table__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "FSCK REPAIR TABLE t",
    r#"(FsckRepairStatement
  (KeywordFsck "FSCK")
  (Whitespace " ")
  (KeywordRepair "REPAIR")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// Databricks CREATE BLOOMFILTER INDEX ON TABLE t FOR COLUMNS (id)
#[test]
fn databricks__commands__create_bloomfilter_index__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CREATE BLOOMFILTER INDEX ON TABLE t FOR COLUMNS (id)",
    r#"(CreateBloomfilterIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordBloomfilter "BLOOMFILTER")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (KeywordColumns "COLUMNS")
  (ParenExpression
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (RParen ")")))"#
  );
}

/// Databricks DROP BLOOMFILTER INDEX ON TABLE t FOR COLUMNS (id)
#[test]
fn databricks__commands__drop_bloomfilter_index__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "DROP BLOOMFILTER INDEX ON TABLE t FOR COLUMNS (id)",
    r#"(DropBloomfilterIndexStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordBloomfilter "BLOOMFILTER")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (KeywordColumns "COLUMNS")
  (ParenExpression
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (RParen ")")))"#
  );
}
