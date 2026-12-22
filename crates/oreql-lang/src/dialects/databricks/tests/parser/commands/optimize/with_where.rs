use super::*;

/// Databricks `OPTIMIZE t WHERE dt = '2024-01-01'` with WHERE clause
#[test]
fn databricks__commands__optimize__with_where__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "OPTIMIZE events WHERE dt = '2024-01-01'",
    r#"(OptimizeTableStatement
  (KeywordOptimize "OPTIMIZE")
  (Whitespace " ")
  (Identifier "events")
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "dt")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "'2024-01-01'")))))"#
  );
}
