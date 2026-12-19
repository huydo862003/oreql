use super::*;

#[test]
fn tsql__delete__alias_from_join__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DELETE t FROM dbo.t t INNER JOIN dbo.src s ON t.id = s.id",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (TableAliasExpression
          (TableReference
            (Whitespace " ")
            (Identifier "dbo")
            (Dot ".")
            (Identifier "t"))
          (Whitespace " ")
          (Identifier "t")))
      (Whitespace " ")
      (KeywordInner "INNER")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (TableAliasExpression
          (TableReference
            (Whitespace " ")
            (Identifier "dbo")
            (Dot ".")
            (Identifier "src"))
          (Whitespace " ")
          (Identifier "s")))
      (JoinOnClause
        (Whitespace " ")
        (KeywordOn "ON")
        (BinaryExpression
          (DotExpression
            (Whitespace " ")
            (Identifier "t")
            (Dot ".")
            (Identifier "id"))
          (Operator
            (Whitespace " ")
            (Eq "="))
          (DotExpression
            (Whitespace " ")
            (Identifier "s")
            (Dot ".")
            (Identifier "id")))))))"#
  );
}
