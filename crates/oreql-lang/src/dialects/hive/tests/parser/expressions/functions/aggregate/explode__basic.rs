use super::*;

#[test]
fn hive__explode__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "EXPLODE(arr)",
    r#"(CallExpression
  (Identifier "EXPLODE")
  (LParen "(")
  (Identifier "arr")
  (RParen ")"))"#
  );
}

/// POSEXPLODE: explode array with position index
#[test]
fn hive__expr__posexplode__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT POSEXPLODE(arr) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "POSEXPLODE")
        (LParen "(")
        (Identifier "arr")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// INLINE: inline an array of structs as a table function
#[test]
fn hive__expr__inline__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT INLINE(arr_of_structs) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "INLINE")
        (LParen "(")
        (Identifier "arr_of_structs")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
