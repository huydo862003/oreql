use super::*;

/// ClickHouse ALTER TABLE ... UPDATE col = val WHERE cond (lightweight mutation)
#[test]
fn clickhouse__alter_table__mutation__update_where__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t UPDATE price = 1 WHERE active = 1",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableMutationClause
    (Whitespace " ")
    (KeywordUpdate "UPDATE")
    (SetClause
      (BinaryExpression
        (Whitespace " ")
        (Identifier "price")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))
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
          (Number "1"))))))"#
  );
}

/// ClickHouse ALTER TABLE UPDATE col = string_literal WHERE id = num
#[test]
fn clickhouse__ddl__alter_table__update_string_literal__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t UPDATE col = 'new' WHERE id = 1",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableMutationClause
    (Whitespace " ")
    (KeywordUpdate "UPDATE")
    (SetClause
      (BinaryExpression
        (Whitespace " ")
        (Identifier "col")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (StringLiteral
          (Whitespace " ")
          (String "'new'"))))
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

/// ClickHouse ALTER TABLE UPDATE multi-col
#[test]
fn clickhouse__alter_table__mutation__update_where__multi_col__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "ALTER TABLE t UPDATE col1 = 1, col2 = 2 WHERE id = 1",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableMutationClause
    (Whitespace " ")
    (KeywordUpdate "UPDATE")
    (SetClause
      (BinaryExpression
        (Whitespace " ")
        (Identifier "col1")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (NumberLiteral
          (Whitespace " ")
          (Number "1")))
      (Comma ",")
      (BinaryExpression
        (Whitespace " ")
        (Identifier "col2")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))))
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
