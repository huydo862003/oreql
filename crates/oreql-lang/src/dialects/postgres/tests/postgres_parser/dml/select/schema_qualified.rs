use super::*;

/// SELECT with schema-qualified table
#[test]
fn postgres__select__schema_qualified_table__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM public.t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (DotExpression
        (Whitespace " ")
        (KeywordPublic "public")
        (Dot ".")
        (Identifier "t")))))"#
  );
}
