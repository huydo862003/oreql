use super::*;

#[test]
fn tsql__select__for_xml_explicit_root__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT 1 AS Tag, NULL AS Parent, id AS [Row!1!Id] FROM t FOR XML EXPLICIT, ROOT('root')",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (AliasExpression
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "Tag"))
      (Comma ",")
      (AliasExpression
        (NullLiteral
          (Whitespace " ")
          (KeywordNull "NULL"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "Parent"))
      (Comma ",")
      (AliasExpression
        (Whitespace " ")
        (Identifier "id")
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "[Row!1!Id]"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (ForXmlClause
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordXml "XML")
    (Whitespace " ")
    (Identifier "EXPLICIT")
    (Comma ",")
    (Whitespace " ")
    (Identifier "ROOT")
    (LParen "(")
    (StringLiteral
      (String "'root'"))
    (RParen ")")))"#
  );
}
