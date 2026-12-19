use super::*;

#[test]
fn mysql__create_table__partition_values_less_than__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE logs (id INT, yr INT) PARTITION BY RANGE (yr) (PARTITION p0 VALUES LESS THAN (2025), PARTITION pmax VALUES LESS THAN MAXVALUE)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "logs"))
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
    (Identifier "yr")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")")
  (PartitionByProperty
    (Whitespace " ")
    (KeywordPartitionBy "PARTITION BY")
    (Whitespace " ")
    (KeywordRange "RANGE")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (Identifier "yr")
      (RParen ")"))
    (Whitespace " ")
    (LParen "(")
    (KeywordPartition "PARTITION")
    (Whitespace " ")
    (Identifier "p0")
    (Whitespace " ")
    (KeywordValues "VALUES")
    (Whitespace " ")
    (Identifier "LESS")
    (Whitespace " ")
    (Identifier "THAN")
    (Whitespace " ")
    (LParen "(")
    (Number "2025")
    (RParen ")")
    (Comma ",")
    (Whitespace " ")
    (KeywordPartition "PARTITION")
    (Whitespace " ")
    (Identifier "pmax")
    (Whitespace " ")
    (KeywordValues "VALUES")
    (Whitespace " ")
    (Identifier "LESS")
    (Whitespace " ")
    (Identifier "THAN")
    (Whitespace " ")
    (KeywordMaxvalue "MAXVALUE")
    (RParen ")")))"#
  );
}
