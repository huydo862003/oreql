use super::*;

/// Spark LATERAL VIEW POSEXPLODE: expands array with positional index
#[test]
fn spark__dml__lateral_view_posexplode__should_parse() {
  assert_tree!(
    SparkDialect,
    "SELECT * FROM t LATERAL VIEW POSEXPLODE(arr) lv AS pos, elem",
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
    (Identifier "lv")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "pos")
    (Comma ",")
    (Whitespace " ")
    (Identifier "elem")))"#
  );
}

/// Spark LATERAL VIEW OUTER preserves rows with empty/null arrays
#[test]
fn spark__select__lateral_view__outer__should_parse() {
  assert_tree!(
    SparkDialect,
    "SELECT t.id, v.col FROM t LATERAL VIEW OUTER explode(arr) v AS col",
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
      (DotExpression
        (Whitespace " ")
        (Identifier "v")
        (Dot ".")
        (Identifier "col"))))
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
      (Identifier "arr")
      (RParen ")"))
    (Whitespace " ")
    (Identifier "v")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "col")))"#
  );
}

/// Spark LATERAL VIEW explodes an array column into rows
#[test]
fn spark__select__lateral_view__should_parse() {
  assert_tree!(
    SparkDialect,
    "SELECT * FROM t LATERAL VIEW explode(tags) tmp AS tag",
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

/// Spark LATERAL VIEW OUTER INLINE(ARRAY(STRUCT(...))) t AS c1, c2
#[test]
fn spark__select__lateral_view__inline_struct__should_parse() {
  assert_tree!(
    SparkDialect,
    "SELECT c1, c2 FROM t LATERAL VIEW OUTER INLINE(ARRAY(STRUCT(1, 'a'))) tv AS c1, c2",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "c1")
      (Comma ",")
      (Whitespace " ")
      (Identifier "c2")))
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
      (Identifier "INLINE")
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
    (Identifier "tv")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "c1")
    (Comma ",")
    (Whitespace " ")
    (Identifier "c2")))"#
  );
}

/// Spark SELECT ... LATERAL VIEW EXPLODE(arr) AS elem
#[test]
fn spark__select__lateral_view_explode__should_parse() {
  assert_tree!(
    SparkDialect,
    "SELECT elem FROM t LATERAL VIEW EXPLODE(arr) tv AS elem",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "elem")))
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
      (Identifier "EXPLODE")
      (LParen "(")
      (Identifier "arr")
      (RParen ")"))
    (Whitespace " ")
    (Identifier "tv")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "elem")))"#
  );
}
