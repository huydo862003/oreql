use super::*;

/// CREATE TABLE with IF NOT EXISTS guard
#[test]
fn postgres__create_table__if_not_exists__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE IF NOT EXISTS t (a INTEGER)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInteger "INTEGER")))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__create_table__if_not_exists_with_pk__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE IF NOT EXISTS t (id SERIAL PRIMARY KEY)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordSerial "SERIAL"))
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")))
  (RParen ")"))"#
  );
}
