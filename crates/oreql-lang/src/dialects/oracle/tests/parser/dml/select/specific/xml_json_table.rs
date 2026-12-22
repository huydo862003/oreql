use super::*;

#[test]
fn oracle__select__json_table__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT jt.name FROM t, JSON_TABLE(t.doc, '$' COLUMNS (name VARCHAR2(50) PATH '$.name')) jt",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "jt")
        (Dot ".")
        (Identifier "name"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))
    (Comma ",")
    (TableExpression
      (TableAliasExpression
        (JsonTableExpression
          (Whitespace " ")
          (KeywordJsonTable "JSON_TABLE")
          (LParen "(")
          (DotExpression
            (Identifier "t")
            (Dot ".")
            (Identifier "doc"))
          (Comma ",")
          (StringLiteral
            (Whitespace " ")
            (String "'$'"))
          (Whitespace " ")
          (KeywordColumns "COLUMNS")
          (Whitespace " ")
          (LParen "(")
          (ColumnDefinition
            (Identifier "name")
            (DataType
              (Whitespace " ")
              (KeywordVarchar2 "VARCHAR2")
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
        (Identifier "jt")))))"#
  );
}

#[test]
fn oracle__select__xmltable__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM XMLTABLE('/root/row' PASSING xml_col COLUMNS a VARCHAR2(100) PATH 'a') t",
    r#"(ErrorNode
  (RParen ")")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn oracle__select__json_table__multi_col__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT jt.id, jt.name FROM t, JSON_TABLE(t.doc, '$' COLUMNS (id NUMBER PATH '$.id', name VARCHAR2(50) PATH '$.name')) jt",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "jt")
        (Dot ".")
        (Identifier "id"))
      (Comma ",")
      (DotExpression
        (Whitespace " ")
        (Identifier "jt")
        (Dot ".")
        (Identifier "name"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))
    (Comma ",")
    (TableExpression
      (TableAliasExpression
        (JsonTableExpression
          (Whitespace " ")
          (KeywordJsonTable "JSON_TABLE")
          (LParen "(")
          (DotExpression
            (Identifier "t")
            (Dot ".")
            (Identifier "doc"))
          (Comma ",")
          (StringLiteral
            (Whitespace " ")
            (String "'$'"))
          (Whitespace " ")
          (KeywordColumns "COLUMNS")
          (Whitespace " ")
          (LParen "(")
          (ColumnDefinition
            (Identifier "id")
            (DataType
              (Whitespace " ")
              (KeywordNumber "NUMBER"))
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
              (KeywordVarchar2 "VARCHAR2")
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
        (Identifier "jt")))))"#
  );
}
