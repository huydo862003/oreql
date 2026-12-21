use super::*;

#[test]
fn tsql__select__string_agg_within_group__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT grp, STRING_AGG(name, ',') WITHIN GROUP (ORDER BY name DESC) FROM dbo.t GROUP BY grp",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "grp")
      (Comma ",")
      (WithinGroupExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "STRING_AGG")
          (LParen "(")
          (Identifier "name")
          (Comma ",")
          (StringLiteral
            (Whitespace " ")
            (String "','"))
          (RParen ")"))
        (Whitespace " ")
        (KeywordWithinGroup "WITHIN GROUP")
        (Whitespace " ")
        (LParen "(")
        (OrderByClause
          (KeywordOrderBy "ORDER BY")
          (OrderedExpression
            (Whitespace " ")
            (Identifier "name")
            (OrderByQualifier
              (Whitespace " ")
              (KeywordDesc "DESC"))))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "dbo")
        (Dot ".")
        (Identifier "t"))))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (Whitespace " ")
    (Identifier "grp")))"#
  );
}
