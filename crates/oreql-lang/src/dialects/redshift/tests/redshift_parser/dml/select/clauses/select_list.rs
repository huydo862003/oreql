use super::*;

#[test]
fn redshift__select__schema_table_star__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT s.t.* FROM s.t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (QualifiedStarExpression
        (Whitespace " ")
        (Identifier "s")
        (Dot ".")
        (Identifier "t")
        (Dot ".")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "s")
        (Dot ".")
        (Identifier "t")))))"#
  );
}
