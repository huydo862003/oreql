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

#[test]
fn tsql__commands__objects_ddl__create_xml_index__schema_qualified__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE XML INDEX sec_xml ON dbo.t(doc) USING XML INDEX pxml_t FOR PATH",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (DataType
    (Whitespace " ")
    (KeywordXml "XML"))
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "sec_xml")
  (Whitespace " ")
  (KeywordOn "ON")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t"))
  (LParen "(")
  (Identifier "doc")
  (RParen ")")
  (Whitespace " ")
  (KeywordUsing "USING")
  (DataType
    (Whitespace " ")
    (KeywordXml "XML"))
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "pxml_t")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (KeywordPath "PATH"))"#
  );
}

#[test]
fn tsql__commands__objects_ddl__create_xml_index__schema_qualified__alt__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE XML INDEX sxi_t ON dbo.t(doc) USING XML INDEX pxml_t FOR VALUE",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (DataType
    (Whitespace " ")
    (KeywordXml "XML"))
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "sxi_t")
  (Whitespace " ")
  (KeywordOn "ON")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t"))
  (LParen "(")
  (Identifier "doc")
  (RParen ")")
  (Whitespace " ")
  (KeywordUsing "USING")
  (DataType
    (Whitespace " ")
    (KeywordXml "XML"))
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "pxml_t")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (KeywordValue "VALUE"))"#
  );
}
