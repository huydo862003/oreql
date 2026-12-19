use super::*;

#[test]
fn tsql__select__for_xml_auto_elements__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT id, name FROM dbo.t FOR XML AUTO, ELEMENTS",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "id"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "name")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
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
    (Identifier "AUTO")
    (Comma ",")
    (Whitespace " ")
    (Identifier "ELEMENTS")))"#
  );
}
