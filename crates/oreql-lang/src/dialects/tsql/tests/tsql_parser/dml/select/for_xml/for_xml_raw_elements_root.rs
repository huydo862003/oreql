use super::*;

#[test]
fn tsql__select__for_xml_raw_elements_root__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT id, name FROM dbo.t FOR XML RAW('item'), ELEMENTS, ROOT('items')",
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
    (Identifier "RAW")
    (LParen "(")
    (StringLiteral
      (String "'item'"))
    (RParen ")")
    (Comma ",")
    (Whitespace " ")
    (Identifier "ELEMENTS")
    (Comma ",")
    (Whitespace " ")
    (Identifier "ROOT")
    (LParen "(")
    (StringLiteral
      (String "'items'"))
    (RParen ")")))"#
  );
}
