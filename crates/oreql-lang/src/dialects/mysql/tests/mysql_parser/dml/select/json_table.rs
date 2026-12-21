use super::*;

#[test]
fn mysql__select__json_table__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT * FROM JSON_TABLE(doc, '$.items[*]' COLUMNS (id INT PATH '$.id', name VARCHAR(50) PATH '$.name')) AS jt",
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
      (TableAliasExpression
        (JsonTableExpression
          (Whitespace " ")
          (KeywordJsonTable "JSON_TABLE")
          (LParen "(")
          (Identifier "doc")
          (Comma ",")
          (StringLiteral
            (Whitespace " ")
            (String "'$.items[*]'"))
          (Whitespace " ")
          (KeywordColumns "COLUMNS")
          (Whitespace " ")
          (LParen "(")
          (ColumnDefinition
            (Identifier "id")
            (DataType
              (Whitespace " ")
              (KeywordInt "INT"))
            (Whitespace " ")
            (KeywordPath "PATH")
            (StringLiteral
              (Whitespace " ")
              (String "'$.id'")))
          (Comma ",")
          (ColumnDefinition
            (Whitespace " ")
            (Identifier "name")
            (DataType
              (Whitespace " ")
              (KeywordVarchar "VARCHAR")
              (DataTypeParameter
                (LParen "(")
                (NumberLiteral
                  (Number "50"))
                (RParen ")")))
            (Whitespace " ")
            (KeywordPath "PATH")
            (StringLiteral
              (Whitespace " ")
              (String "'$.name'")))
          (RParen ")")
          (RParen ")"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "jt")))))"#
  );
}
