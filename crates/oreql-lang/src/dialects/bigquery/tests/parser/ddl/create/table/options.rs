use super::*;

/// BigQuery CREATE TABLE OPTIONS with multiple key-value pairs
#[test]
fn bigquery__create_table__options__multi__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE TABLE t (a INT64) OPTIONS(friendly_name = 'x', description = 'y')",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInt64 "INT64")))
  (RParen ")")
  (OptionsProperty
    (Whitespace " ")
    (KeywordOptions "OPTIONS")
    (TupleExpression
      (LParen "(")
      (BinaryExpression
        (Identifier "friendly_name")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (StringLiteral
          (Whitespace " ")
          (String "'x'")))
      (Comma ",")
      (BinaryExpression
        (Whitespace " ")
        (Identifier "description")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (StringLiteral
          (Whitespace " ")
          (String "'y'")))
      (RParen ")"))))"#
  );
}

/// BigQuery CREATE TABLE ... OPTIONS(...) table property clause
#[test]
fn bigquery__create_table__options__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE TABLE t (a INT64) OPTIONS(friendly_name = 'my_table')",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInt64 "INT64")))
  (RParen ")")
  (OptionsProperty
    (Whitespace " ")
    (KeywordOptions "OPTIONS")
    (ParenExpression
      (LParen "(")
      (BinaryExpression
        (Identifier "friendly_name")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (StringLiteral
          (Whitespace " ")
          (String "'my_table'")))
      (RParen ")"))))"#
  );
}

/// BigQuery CREATE TABLE column-level OPTIONS clause
#[test]
fn bigquery__create_table__column_options__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE TABLE t (col STRING OPTIONS (description='a col'))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "col")
    (DataType
      (Whitespace " ")
      (KeywordString "STRING"))
    (OptionsProperty
      (Whitespace " ")
      (KeywordOptions "OPTIONS")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (BinaryExpression
          (Identifier "description")
          (Operator
            (Eq "="))
          (StringLiteral
            (String "'a col'")))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

/// BigQuery CREATE TABLE comprehensive OPTIONS with multiple properties
#[test]
fn bigquery__create_table__comprehensive_options__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE TABLE t (id INT64) OPTIONS (partition_expiration_days=7, require_partition_filter=true, description='test')",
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
      (KeywordInt64 "INT64")))
  (RParen ")")
  (OptionsProperty
    (Whitespace " ")
    (KeywordOptions "OPTIONS")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (Identifier "partition_expiration_days")
        (Operator
          (Eq "="))
        (NumberLiteral
          (Number "7")))
      (Comma ",")
      (BinaryExpression
        (Whitespace " ")
        (Identifier "require_partition_filter")
        (Operator
          (Eq "="))
        (BooleanLiteral
          (KeywordTrue "true")))
      (Comma ",")
      (BinaryExpression
        (Whitespace " ")
        (Identifier "description")
        (Operator
          (Eq "="))
        (StringLiteral
          (String "'test'")))
      (RParen ")"))))"#
  );
}
