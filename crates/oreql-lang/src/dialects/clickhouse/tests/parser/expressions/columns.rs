use super::*;

/// ClickHouse COLUMNS('regex') column selection
#[test]
fn clickhouse__expr__columns_regex__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "COLUMNS('col_.*')",
    r#"(CallExpression
  (Identifier "COLUMNS")
  (LParen "(")
  (StringLiteral
    (String "'col_.*'"))
  (RParen ")"))"#
  );
}

/// ClickHouse COLUMNS(['col1','col2']) explicit column list (array literal inside COLUMNS)
#[test]
fn clickhouse__expr__columns_array_list__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT COLUMNS(['col1', 'col2']) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "COLUMNS")
        (LParen "(")
        (ArrayExpression
          (LBracket "[")
          (StringLiteral
            (String "'col1'"))
          (Comma ",")
          (StringLiteral
            (Whitespace " ")
            (String "'col2'"))
          (RBracket "]"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
