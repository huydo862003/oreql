use super::*;

#[test]
fn mysql__create_table__like_table__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t2 LIKE t1",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t2"))
  (TableCopyClause
    (Whitespace " ")
    (KeywordLike "LIKE")
    (TableReference
      (Whitespace " ")
      (Identifier "t1"))))"#
  );
}
