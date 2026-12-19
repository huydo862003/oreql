use super::*;

#[test]
fn postgres__select__table_statement__should_parse() {
  assert_tree!(
    PostgresDialect,
    "TABLE users ORDER BY id LIMIT 10",
    r#"(TableStatement
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "users"))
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
