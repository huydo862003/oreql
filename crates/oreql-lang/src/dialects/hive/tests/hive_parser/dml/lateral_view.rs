use super::*;

#[test]
fn hive__select__lateral_view_posexplode__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT id, pos, tag FROM t LATERAL VIEW posexplode(tags) tmp AS pos, tag",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "pos")
      (Comma ",")
      (Whitespace " ")
      (Identifier "tag")))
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
      (Identifier "posexplode")
      (LParen "(")
      (Identifier "tags")
      (RParen ")"))
    (Whitespace " ")
    (Identifier "tmp")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "pos")
    (Comma ",")
    (Whitespace " ")
    (Identifier "tag")))"#
  );
}

#[test]
fn hive__select__lateral_view_inline__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT id, field FROM t LATERAL VIEW inline(ARRAY(STRUCT(1, 'a'))) tmp AS id, field",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "field")))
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
      (Identifier "inline")
      (LParen "(")
      (ArrayExpression
        (KeywordArray "ARRAY")
        (LParen "(")
        (StructExpression
          (KeywordStruct "STRUCT")
          (LParen "(")
          (NumberLiteral
            (Number "1"))
          (Comma ",")
          (StringLiteral
            (Whitespace " ")
            (String "'a'"))
          (RParen ")"))
        (RParen ")"))
      (RParen ")"))
    (Whitespace " ")
    (Identifier "tmp")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "id")
    (Comma ",")
    (Whitespace " ")
    (Identifier "field")))"#
  );
}

#[test]
fn hive__select__lateral_view_explode__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT id, tag FROM t LATERAL VIEW explode(tags) tmp AS tag",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "tag")))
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
      (Identifier "explode")
      (LParen "(")
      (Identifier "tags")
      (RParen ")"))
    (Whitespace " ")
    (Identifier "tmp")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "tag")))"#
  );
}

#[test]
fn hive__select__lateral_view_outer__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT id FROM t LATERAL VIEW OUTER explode(tags) tmp AS tag",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (LateralViewClause
    (Whitespace " ")
    (KeywordLateralView "LATERAL VIEW")
    (Whitespace " ")
    (KeywordOuter "OUTER")
    (CallExpression
      (Whitespace " ")
      (Identifier "explode")
      (LParen "(")
      (Identifier "tags")
      (RParen ")"))
    (Whitespace " ")
    (Identifier "tmp")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "tag")))"#
  );
}

#[test]
fn hive__select__multiple_lateral_views__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT id, tag, kv FROM t LATERAL VIEW explode(tags) t1 AS tag LATERAL VIEW explode(kvs) t2 AS kv",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "tag")
      (Comma ",")
      (Whitespace " ")
      (Identifier "kv")))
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
      (Identifier "explode")
      (LParen "(")
      (Identifier "tags")
      (RParen ")"))
    (Whitespace " ")
    (Identifier "t1")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "tag"))
  (LateralViewClause
    (Whitespace " ")
    (KeywordLateralView "LATERAL VIEW")
    (CallExpression
      (Whitespace " ")
      (Identifier "explode")
      (LParen "(")
      (Identifier "kvs")
      (RParen ")"))
    (Whitespace " ")
    (Identifier "t2")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "kv")))"#
  );
}
