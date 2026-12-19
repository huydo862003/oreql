use super::*;

#[test]
fn postgres__create_table__like_table__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t2 (LIKE t1)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t2"))
  (Whitespace " ")
  (LParen "(")
  (TableCopyClause
    (KeywordLike "LIKE")
    (TableReference
      (Whitespace " ")
      (Identifier "t1")))
  (RParen ")"))"#
  );
}
