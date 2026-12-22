use super::*;

#[test]
fn tsql__commands__create_xml_schema_collection__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE XML SCHEMA COLLECTION dbo.my_xsd AS N'<xsd:schema />'",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (DataType
    (Whitespace " ")
    (KeywordXml "XML"))
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (Whitespace " ")
  (Identifier "COLLECTION")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "my_xsd"))
  (Whitespace " ")
  (KeywordAs "AS")
  (StringLiteral
    (Whitespace " ")
    (NationalString "N'<xsd:schema />'")))"#
  );
}
