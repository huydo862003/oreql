use super::*;

#[test]
fn hive__between__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "age BETWEEN 18 AND 65",
    r#"(BetweenExpression
  (Identifier "age")
  (Whitespace " ")
  (KeywordBetween "BETWEEN")
  (NumberLiteral
    (Whitespace " ")
    (Number "18"))
  (Whitespace " ")
  (KeywordAnd "AND")
  (NumberLiteral
    (Whitespace " ")
    (Number "65")))"#
  );
}

#[test]
fn hive__not_between__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "age NOT BETWEEN 18 AND 65",
    r#"(BetweenExpression
  (Identifier "age")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordBetween "BETWEEN")
  (NumberLiteral
    (Whitespace " ")
    (Number "18"))
  (Whitespace " ")
  (KeywordAnd "AND")
  (NumberLiteral
    (Whitespace " ")
    (Number "65")))"#
  );
}

#[test]
fn hive__is_null__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "col IS NULL",
    r#"(IsExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordIs "IS")
  (NullLiteral
    (Whitespace " ")
    (KeywordNull "NULL")))"#
  );
}

#[test]
fn hive__is_not_null__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "col IS NOT NULL",
    r#"(IsExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordNot "NOT")
  (NullLiteral
    (Whitespace " ")
    (KeywordNull "NULL")))"#
  );
}

#[test]
fn hive__in_list__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "status IN ('active', 'pending')",
    r#"(InExpression
  (Identifier "status")
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (LParen "(")
  (StringLiteral
    (String "'active'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'pending'"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__not_in_list__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "status NOT IN ('deleted')",
    r#"(InExpression
  (Identifier "status")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (LParen "(")
  (StringLiteral
    (String "'deleted'"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__is_distinct_from__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "a IS DISTINCT FROM b",
    r#"(IsExpression
  (Identifier "a")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordDistinct "DISTINCT")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn hive__exists__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "EXISTS (SELECT 1 FROM t)",
    r#"(ExistsExpression
  (KeywordExists "EXISTS")
  (SubqueryExpression
    (Whitespace " ")
    (LParen "(")
    (SelectStatement
      (SelectClause
        (KeywordSelect "SELECT")
        (SelectExpressionList
          (NumberLiteral
            (Whitespace " ")
            (Number "1"))))
      (FromClause
        (Whitespace " ")
        (KeywordFrom "FROM")
        (TableExpression
          (Whitespace " ")
          (Identifier "t"))))
    (RParen ")")))"#
  );
}

#[test]
fn hive__between_and_compound__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "x BETWEEN 1 AND 10 AND y > 0",
    r#"(BinaryExpression
  (BetweenExpression
    (Identifier "x")
    (Whitespace " ")
    (KeywordBetween "BETWEEN")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (Whitespace " ")
    (KeywordAnd "AND")
    (NumberLiteral
      (Whitespace " ")
      (Number "10")))
  (Operator
    (Whitespace " ")
    (KeywordAnd "AND"))
  (BinaryExpression
    (Whitespace " ")
    (Identifier "y")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (NumberLiteral
      (Whitespace " ")
      (Number "0"))))"#
  );
}

#[test]
fn hive__not_exists__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "NOT EXISTS (SELECT 1 FROM t WHERE id = 1)",
    r#"(UnaryExpression
  (Operator
    (KeywordNot "NOT"))
  (ExistsExpression
    (Whitespace " ")
    (KeywordExists "EXISTS")
    (SubqueryExpression
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (SelectExpressionList
            (NumberLiteral
              (Whitespace " ")
              (Number "1"))))
        (FromClause
          (Whitespace " ")
          (KeywordFrom "FROM")
          (TableExpression
            (Whitespace " ")
            (Identifier "t")))
        (WhereClause
          (Whitespace " ")
          (KeywordWhere "WHERE")
          (BinaryExpression
            (Whitespace " ")
            (Identifier "id")
            (Operator
              (Whitespace " ")
              (Eq "="))
            (NumberLiteral
              (Whitespace " ")
              (Number "1")))))
      (RParen ")"))))"#
  );
}
