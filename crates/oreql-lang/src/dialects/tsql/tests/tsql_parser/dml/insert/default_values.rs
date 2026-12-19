use super::*;

#[test]
fn tsql__insert__default_values__should_parse() {
  assert_tree!(
    TsqlDialect,
    "INSERT INTO t DEFAULT VALUES",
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
    (KeywordValues "VALUES")))"#
  );
}
