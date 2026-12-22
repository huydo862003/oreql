use super::*;

#[test]
fn tsql__select__for_xml_auto_type_elements__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT id, name FROM dbo.t FOR XML AUTO, TYPE, ELEMENTS",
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
    (KeywordAuto "AUTO")
    (Comma ",")
    (Whitespace " ")
    (KeywordType "TYPE")
    (Comma ",")
    (Whitespace " ")
    (Identifier "ELEMENTS")))"#
  );
}
