use super::*;

#[test]
fn tsql__commands__create_primary_xml_index__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE PRIMARY XML INDEX pxml_t ON dbo.t(doc)",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordPrimary "PRIMARY")
  (DataType
    (Whitespace " ")
    (KeywordXml "XML"))
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "pxml_t")
  (Whitespace " ")
  (KeywordOn "ON")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t"))
  (LParen "(")
  (Identifier "doc")
  (RParen ")"))"#
  );
}
