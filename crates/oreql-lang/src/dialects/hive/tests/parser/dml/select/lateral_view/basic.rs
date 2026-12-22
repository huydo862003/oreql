use super::*;

/// Hive LATERAL VIEW POSEXPLODE(arr) t AS pos, val: explode with position index
#[test]
fn hive__select__lateral_view__posexplode__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT t.id, pos, val FROM t LATERAL VIEW POSEXPLODE(arr) v AS pos, val",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "t")
        (Dot ".")
        (Identifier "id"))
      (Comma ",")
      (Whitespace " ")
      (Identifier "pos")
      (Comma ",")
      (Whitespace " ")
      (Identifier "val")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (LateralViewClause
    (Whitespace " ")
    (KeywordLateralView "LATERAL VIEW")
    (CallExpression
      (Whitespace " ")
      (Identifier "POSEXPLODE")
      (LParen "(")
      (Identifier "arr")
      (RParen ")"))
    (Whitespace " ")
    (Identifier "v")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "pos")
    (Comma ",")
    (Whitespace " ")
    (Identifier "val")))"#
  );
}

/// Hive LATERAL VIEW JSON_TUPLE(col, 'k1', 'k2') t AS v1, v2
#[test]
fn hive__select__lateral_view__json_tuple__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT t.id, v1, v2 FROM t LATERAL VIEW JSON_TUPLE(json_col, 'key1', 'key2') jt AS v1, v2",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "t")
        (Dot ".")
        (Identifier "id"))
      (Comma ",")
      (Whitespace " ")
      (Identifier "v1")
      (Comma ",")
      (Whitespace " ")
      (Identifier "v2")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (LateralViewClause
    (Whitespace " ")
    (KeywordLateralView "LATERAL VIEW")
    (CallExpression
      (Whitespace " ")
      (Identifier "JSON_TUPLE")
      (LParen "(")
      (Identifier "json_col")
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'key1'"))
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'key2'"))
      (RParen ")"))
    (Whitespace " ")
    (Identifier "jt")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "v1")
    (Comma ",")
    (Whitespace " ")
    (Identifier "v2")))"#
  );
}

/// Hive SELECT with backtick regex column spec (backtick identifier)
#[test]
fn hive__select__backtick_regex_column__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT `col.*` FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "`col.*`")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
