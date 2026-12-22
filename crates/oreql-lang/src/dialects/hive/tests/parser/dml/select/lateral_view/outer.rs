use super::*;

/// Hive `LATERAL VIEW OUTER explode(arr)` preserves rows with empty arrays
#[test]
fn hive__select__lateral_view__outer__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT t.id, v.col FROM t LATERAL VIEW OUTER explode(arr) v AS col",
    "(SelectStatement\n  (SelectClause\n    (KeywordSelect \"SELECT\")\n    (SelectExpressionList\n      (DotExpression\n        (Whitespace \" \")\n        (Identifier \"t\")\n        (Dot \".\")\n        (Identifier \"id\"))\n      (Comma \",\")\n      (DotExpression\n        (Whitespace \" \")\n        (Identifier \"v\")\n        (Dot \".\")\n        (Identifier \"col\"))))\n  (FromClause\n    (Whitespace \" \")\n    (KeywordFrom \"FROM\")\n    (TableExpression\n      (Whitespace \" \")\n      (Identifier \"t\")))\n  (LateralViewClause\n    (Whitespace \" \")\n    (KeywordLateralView \"LATERAL VIEW\")\n    (Whitespace \" \")\n    (KeywordOuter \"OUTER\")\n    (CallExpression\n      (Whitespace \" \")\n      (Identifier \"explode\")\n      (LParen \"(\")\n      (Identifier \"arr\")\n      (RParen \")\"))\n    (Whitespace \" \")\n    (Identifier \"v\")\n    (Whitespace \" \")\n    (KeywordAs \"AS\")\n    (Whitespace \" \")\n    (Identifier \"col\")))"
  );
}
