use super::*;

/// ClickHouse ALTER TABLE DELETE WHERE id = 1 (lightweight delete with simple id filter)
#[test]
fn clickhouse__ddl__alter_table__delete_where_id__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t DELETE WHERE id = 1",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableMutationClause
    (Whitespace " ")
    (KeywordDelete "DELETE")
    (WhereClause
      (Whitespace " ")
      (KeywordWhere "WHERE")
      (BinaryExpression
        (Whitespace " ")
        (Identifier "id")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}

/// ClickHouse ALTER TABLE ... DELETE WHERE cond (lightweight delete mutation)
#[test]
fn clickhouse__alter_table__mutation__delete_where__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t DELETE WHERE active = 0",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableMutationClause
    (Whitespace " ")
    (KeywordDelete "DELETE")
    (WhereClause
      (Whitespace " ")
      (KeywordWhere "WHERE")
      (BinaryExpression
        (Whitespace " ")
        (Identifier "active")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (NumberLiteral
          (Whitespace " ")
          (Number "0"))))))"#
  );
}
