use super::*;

/// INSERT DEFAULT VALUES
#[test]
fn postgres__insert__default_values__should_parse() {
  assert_tree!(
    PostgresDialect,
    "INSERT INTO t DEFAULT VALUES",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t"))
  (ValuesClause
    (Whitespace " ")
    (KeywordDefault "DEFAULT")
    (Whitespace " ")
    (KeywordValues "VALUES")))"#
  );
}
