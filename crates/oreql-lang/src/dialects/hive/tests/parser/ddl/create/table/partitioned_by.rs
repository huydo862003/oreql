use super::*;

/// Hive CREATE TABLE ... PARTITIONED BY (col type, ...): partition column definitions
#[test]
fn hive__create_table__partitioned_by__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE sales (id BIGINT) PARTITIONED BY (year INT, month INT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "sales")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordBigint "BIGINT")))
  (RParen ")")
  (PartitionByProperty
    (Whitespace " ")
    (KeywordPartitionedBy "PARTITIONED BY")
    (Whitespace " ")
    (LParen "(")
    (ColumnDefinition
      (Identifier "year")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT")))
    (Comma ",")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "month")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT")))
    (RParen ")")))"#
  );
}
