use super::*;

#[test]
fn postgres__select__table_statement__should_parse() {
  assert_tree!(
    PostgresDialect,
    "TABLE users ORDER BY id LIMIT 10",
    r#"(TableStatement
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "users")
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "id")))
  (LimitClause
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "10"))))"#
  );
}

#[test]
fn postgres__select__table_statement_schema_qualified__should_parse() {
  assert_tree!(
    PostgresDialect,
    "TABLE myschema.t",
    r#"(TableStatement
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "t")))"#
  );
}

#[test]
fn postgres__select__table_statement_quoted__should_parse() {
  assert_tree!(
    PostgresDialect,
    "TABLE \"my_table\"",
    r#"(TableStatement
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "\"my_table\""))"#
  );
}
