use super::*;

#[test]
fn tsql__select__for_xml_path_root_type__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT id, name FROM dbo.t FOR XML PATH('row'), ROOT('rows'), TYPE",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "name")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "dbo")
        (Dot ".")
        (Identifier "t"))))
  (ForXmlClause
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordXml "XML")
    (Whitespace " ")
    (KeywordPath "PATH")
    (LParen "(")
    (StringLiteral
      (String "'row'"))
    (RParen ")")
    (Comma ",")
    (Whitespace " ")
    (Identifier "ROOT")
    (LParen "(")
    (StringLiteral
      (String "'rows'"))
    (RParen ")")
    (Comma ",")
    (Whitespace " ")
    (KeywordType "TYPE")))"#
  );
}
