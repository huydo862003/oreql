use super::*;

/// DESCRIBE TABLE t: full form with TABLE keyword
#[test]
fn databricks__describe_table__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "DESCRIBE TABLE t",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// Databricks `DESCRIBE DETAIL t`: show detailed table metadata
#[test]
fn databricks__describe_detail__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "DESCRIBE DETAIL t",
    r#"(DescribeStatement
  (KeywordDescribe "DESCRIBE")
  (Whitespace " ")
  (KeywordDetail "DETAIL")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// OPTIMIZE t: basic Delta Lake optimize
#[test]
fn databricks__optimize__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "OPTIMIZE t",
    r#"(OptimizeTableStatement
  (KeywordOptimize "OPTIMIZE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// OPTIMIZE t WHERE date > '2024-01-01': optimize with partition filter
#[test]
fn databricks__optimize_where__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "OPTIMIZE t WHERE date > '2024-01-01'",
    r#"(OptimizeTableStatement
  (KeywordOptimize "OPTIMIZE")
  (Whitespace " ")
  (Identifier "t")
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (DateLiteral
        (Whitespace " ")
        (KeywordDate "date"))
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (StringLiteral
        (Whitespace " ")
        (String "'2024-01-01'")))))"#
  );
}

/// CONVERT TO DELTA t: simple table identifier
#[test]
fn databricks__convert_to_delta__table_identifier__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CONVERT TO DELTA t",
    r#"(ConvertToDeltaStatement
  (KeywordConvert "CONVERT")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (KeywordDelta "DELTA")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

/// CLONE t SHALLOW CLONE source_t - Databricks shallow table clone
#[test]
fn databricks__clone_shallow__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "CLONE t SHALLOW CLONE source_t",
    r#"(CloneStatement
  (KeywordClone "CLONE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordShallow "SHALLOW")
  (Whitespace " ")
  (KeywordClone "CLONE")
  (Whitespace " ")
  (Identifier "source_t"))"#
  );
}

/// RESTORE TABLE t TO VERSION AS OF 5
#[test]
fn databricks__restore_table_version__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "RESTORE TABLE t TO VERSION AS OF 5",
    r#"(RestoreStatement
  (KeywordRestore "RESTORE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (KeywordVersion "VERSION")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordOf "OF")
  (Whitespace " ")
  (Number "5"))"#
  );
}

/// DISPLAY t (Databricks notebook display command)
#[test]
fn databricks__display__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "DISPLAY t",
    r#"(DisplayStatement
  (KeywordDisplay "DISPLAY")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
