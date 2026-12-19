use super::*;

#[test]
fn tsql__select__for_xml_auto_type_elements__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT id, name FROM dbo.t FOR XML AUTO, TYPE, ELEMENTS",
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
    (KeywordType "TYPE")
    (Comma ",")
    (Whitespace " ")
    (Identifier "ELEMENTS")))"#
  );
}
