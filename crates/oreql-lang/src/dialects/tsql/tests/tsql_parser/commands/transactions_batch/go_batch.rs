use super::*;

#[test]
fn tsql__commands__go_batch_separator__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT 1\nGO\nSELECT 2",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}
