use super::*;

/// Redshift WITH cte DELETE
#[test]
fn redshift__delete__with_cte__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "WITH old AS (SELECT id FROM src) DELETE FROM t WHERE id IN (SELECT id FROM old)",
    r#"(DeleteStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "old")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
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
            (Identifier "src"))))
      (RParen ")")))
  (Whitespace " ")
  (KeywordDelete "DELETE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (InExpression
      (Whitespace " ")
      (Identifier "id")
      (Whitespace " ")
      (KeywordIn "IN")
      (Whitespace " ")
      (LParen "(")
      (SubqueryExpression
        (SelectStatement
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
              (Identifier "old")))))
      (RParen ")"))))"#
  );
}

/// Redshift DELETE FROM t USING other WHERE
#[test]
fn redshift__delete__using__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DELETE FROM t USING other WHERE t.id = other.id",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (UsingClause
    (Whitespace " ")
    (KeywordUsing "USING")
    (TableExpression
      (Whitespace " ")
      (Identifier "other")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "t")
        (Dot ".")
        (Identifier "id"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (DotExpression
        (Whitespace " ")
        (Identifier "other")
        (Dot ".")
        (Identifier "id")))))"#
  );
}

/// Redshift DELETE t (FROM keyword optional)
#[test]
fn redshift__delete__from_optional__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DELETE t WHERE id = 1",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (Whitespace " ")
  (Identifier "t")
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
        (Number "1")))))"#
  );
}

#[test]
fn redshift__delete__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DELETE FROM users WHERE id = 1",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "users")))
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
        (Number "1")))))"#
  );
}

/// Redshift DELETE FROM with subquery IN clause
#[test]
fn redshift__delete__with_subquery_in__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "DELETE FROM t WHERE id IN (SELECT id FROM mv)",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (InExpression
      (Whitespace " ")
      (Identifier "id")
      (Whitespace " ")
      (KeywordIn "IN")
      (Whitespace " ")
      (LParen "(")
      (SubqueryExpression
        (SelectStatement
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
              (Identifier "mv")))))
      (RParen ")"))))"#
  );
}
