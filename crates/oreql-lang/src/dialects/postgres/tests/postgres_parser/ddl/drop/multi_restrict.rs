use super::*;

#[test]
fn postgres__drop_table__multi_restrict__should_parse() {
  assert_tree!(
    PostgresDialect,
    "DROP TABLE t1, t2 RESTRICT",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t1"))
  (Comma ",")
  (TableReference
    (Whitespace " ")
    (Identifier "t2"))
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordRestrict "RESTRICT")))"#
  );
}
