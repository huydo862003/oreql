use super::*;

/// SELECT DISTINCT
#[test]
fn select_distinct() {
  assert_tree!(
    "SELECT DISTINCT a FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SetQuantifier
      (Whitespace " ")
      (KeywordDistinct "DISTINCT"))
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
