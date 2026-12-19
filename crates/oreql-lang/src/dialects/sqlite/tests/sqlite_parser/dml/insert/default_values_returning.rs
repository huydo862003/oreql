use super::*;

#[test]
fn sqlite__insert__default_values_returning__should_parse() {
  assert_tree!(
    SqliteDialect,
    "INSERT INTO t DEFAULT VALUES RETURNING id",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (ValuesClause
    (Whitespace " ")
    (KeywordDefault "DEFAULT")
    (Whitespace " ")
    (KeywordValues "VALUES"))
  (ReturningClause
    (Whitespace " ")
    (KeywordReturning "RETURNING")
    (ColumnReference
      (Whitespace " ")
      (Identifier "id"))))"#
  );
}
