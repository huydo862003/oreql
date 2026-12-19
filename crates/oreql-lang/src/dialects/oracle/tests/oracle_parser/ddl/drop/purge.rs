use super::*;

#[test]
fn oracle__drop_table__cascade_constraints_purge__should_parse() {
  assert_tree!(
    OracleDialect,
    "DROP TABLE t CASCADE CONSTRAINTS PURGE",
    r#"(DropTableStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (DropBehaviorClause
    (Whitespace " ")
    (KeywordCascade "CASCADE"))
  (Whitespace " ")
  (KeywordConstraints "CONSTRAINTS")
  (Whitespace " ")
  (KeywordPurge "PURGE"))"#
  );
}
