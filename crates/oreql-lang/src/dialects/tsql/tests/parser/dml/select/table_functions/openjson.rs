use super::*;

#[test]
fn tsql__select__openjson_with__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT * FROM OPENJSON(@json) WITH (id INT '$.id', name NVARCHAR(50) '$.name')",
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
          (Identifier "OPENJSON")
          (LParen "(")
          (PositionalParameter
            (Parameter "@json"))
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
          (StringLiteral
            (Whitespace " ")
            (String "'$.id'"))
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
          (StringLiteral
            (Whitespace " ")
            (String "'$.name'"))
          (RParen ")"))))))"#
  );
}
