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
