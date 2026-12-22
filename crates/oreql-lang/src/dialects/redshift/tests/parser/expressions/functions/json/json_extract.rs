use super::*;

#[test]
fn redshift__json_extract_array_element_text__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "JSON_EXTRACT_ARRAY_ELEMENT_TEXT('[1,2,3]', 0)",
    r#"(CallExpression
  (Identifier "JSON_EXTRACT_ARRAY_ELEMENT_TEXT")
  (LParen "(")
  (StringLiteral
    (String "'[1,2,3]'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}

/// Redshift JSON_EXTRACT_PATH_TEXT function
#[test]
fn redshift__expr__json_extract_path_text__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT JSON_EXTRACT_PATH_TEXT(col, 'key') FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "JSON_EXTRACT_PATH_TEXT")
        (LParen "(")
        (Identifier "col")
        (Comma ",")
        (StringLiteral
          (Whitespace " ")
          (String "'key'"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
