use super::*;

/// Hive `LATERAL VIEW explode(arr) alias AS col` table-generating function
#[test]
fn hive__select__lateral_view__explode__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT t.id, v.col FROM t LATERAL VIEW explode(arr) v AS col",
    "(SelectStatement\n  (SelectClause\n    (KeywordSelect \"SELECT\")\n    (SelectExpressionList\n      (DotExpression\n        (Whitespace \" \")\n        (Identifier \"t\")\n        (Dot \".\")\n        (Identifier \"id\"))\n      (Comma \",\")\n      (DotExpression\n        (Whitespace \" \")\n        (Identifier \"v\")\n        (Dot \".\")\n        (Identifier \"col\"))))\n  (FromClause\n    (Whitespace \" \")\n    (KeywordFrom \"FROM\")\n    (TableExpression\n      (Whitespace \" \")\n      (Identifier \"t\")))\n  (LateralViewClause\n    (Whitespace \" \")\n    (KeywordLateralView \"LATERAL VIEW\")\n    (CallExpression\n      (Whitespace \" \")\n      (Identifier \"explode\")\n      (LParen \"(\")\n      (Identifier \"arr\")\n      (RParen \")\"))\n    (Whitespace \" \")\n    (Identifier \"v\")\n    (Whitespace \" \")\n    (KeywordAs \"AS\")\n    (Whitespace \" \")\n    (Identifier \"col\")))"
  );
}

/// LATERAL VIEW EXPLODE before FROM parses LATERAL VIEW clause then FROM clause
#[test]
fn hive__expr__lateral_view_explode_in_select__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT LATERAL VIEW EXPLODE(arr) t AS elem FROM src",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList))
  (LateralViewClause
    (Whitespace " ")
    (KeywordLateralView "LATERAL VIEW")
    (CallExpression
      (Whitespace " ")
      (Identifier "EXPLODE")
      (LParen "(")
      (Identifier "arr")
      (RParen ")"))
    (Whitespace " ")
    (Identifier "t")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "elem"))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "src"))))"#
  );
}
