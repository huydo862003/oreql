use super::*;

#[test]
fn postgres__create_table__char_column__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (code CHAR(10))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "code")
    (DataType
      (Whitespace " ")
      (KeywordChar "CHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "10"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__create_table__json_column__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (payload JSON)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "payload")
    (DataType
      (Whitespace " ")
      (KeywordJson "JSON")))
  (RParen ")"))"#
  );
}

/// Postgres CLOB large object string type
#[test]
fn postgres__create_table__clob_column__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (content CLOB)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "content")
    (DataType
      (Whitespace " ")
      (KeywordClob "CLOB")))
  (RParen ")"))"#
  );
}
