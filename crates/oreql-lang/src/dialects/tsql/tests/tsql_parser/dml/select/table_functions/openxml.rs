use super::*;

#[test]
fn tsql__select__openxml_with__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT * FROM OPENXML(@doc, '/Root/Item', 2) WITH (id INT, name NVARCHAR(50))",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableWithExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "OPENXML")
          (LParen "(")
          (PositionalParameter
            (Parameter "@doc"))
          (Comma ",")
          (StringLiteral
            (Whitespace " ")
            (String "'/Root/Item'"))
          (Comma ",")
          (NumberLiteral
            (Whitespace " ")
            (Number "2"))
          (RParen ")"))
        (WithProperty
          (Whitespace " ")
          (KeywordWith "WITH")
          (Whitespace " ")
          (LParen "(")
          (Identifier "id")
          (DataType
            (Whitespace " ")
            (KeywordInt "INT"))
          (Comma ",")
          (Whitespace " ")
          (Identifier "name")
          (DataType
            (Whitespace " ")
            (KeywordNvarchar "NVARCHAR")
            (DataTypeParameter
              (LParen "(")
              (NumberLiteral
                (Number "50"))
              (RParen ")")))
          (RParen ")"))))))"#
  );
}
