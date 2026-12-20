use super::*;

#[test]
fn postgres__create_table__of_type__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t OF my_type",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TableOfClause
    (Whitespace " ")
    (KeywordOf "OF")
    (Whitespace " ")
    (Identifier "my_type")))"#
  );
}
