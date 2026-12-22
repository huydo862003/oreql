use super::*;

/// Hive CREATE TABLE ... STORED AS ORC (columnar format for analytics)
#[test]
fn hive__create_table__stored_as__orc__should_parse() {
  assert_tree!(
    HiveDialect,
    "CREATE TABLE t (id BIGINT) STORED AS ORC",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordBigint "BIGINT")))
  (RParen ")")
  (StoredAsProperty
    (Whitespace " ")
    (KeywordStored "STORED")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "ORC")))"#
  );
}
