use super::*;

/// Oracle `CAST(MULTISET(subquery) AS collection_type)` multiset cast
#[test]
fn oracle__cast_multiset__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT CAST(MULTISET(SELECT 1 FROM dual) AS SYS.ODCINUMBERLIST) FROM dual",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (KeywordCast "CAST")
        (LParen "(")
        (CastArgumentSpecialForm
          (CallExpression
            (KeywordMultiset "MULTISET")
            (SubqueryExpression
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
                    (Identifier "dual"))))
              (RParen ")")))
          (Whitespace " ")
          (KeywordAs "AS")
          (DataType
            (Whitespace " ")
            (Identifier "SYS")
            (Dot ".")
            (Identifier "ODCINUMBERLIST")))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "dual"))))"#
  );
}

/// Oracle `CAST(expr AS type DEFAULT return_value ON CONVERSION ERROR)` cast with error handling
#[test]
fn oracle__cast_default_on_conversion_error__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT CAST('abc' AS NUMBER DEFAULT 0 ON CONVERSION ERROR) FROM dual",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (KeywordCast "CAST")
        (LParen "(")
        (CastArgumentSpecialForm
          (StringLiteral
            (String "'abc'"))
          (Whitespace " ")
          (KeywordAs "AS")
          (DataType
            (Whitespace " ")
            (KeywordNumber "NUMBER"))
          (Whitespace " ")
          (KeywordDefault "DEFAULT")
          (NumberLiteral
            (Whitespace " ")
            (Number "0"))
          (Whitespace " ")
          (KeywordOn "ON")
          (Whitespace " ")
          (Identifier "CONVERSION")
          (Whitespace " ")
          (Identifier "ERROR"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "dual"))))"#
  );
}

/// Oracle LISTAGG(col, ',') WITHIN GROUP (ORDER BY col) aggregate
#[test]
fn oracle__expr__listagg__should_parse() {
  assert_expression!(
    OracleDialect,
    "LISTAGG(name, ',') WITHIN GROUP (ORDER BY name)",
    r#"(WithinGroupExpression
  (CallExpression
    (Identifier "LISTAGG")
    (LParen "(")
    (Identifier "name")
    (Comma ",")
    (StringLiteral
      (Whitespace " ")
      (String "','"))
    (RParen ")"))
  (Whitespace " ")
  (KeywordWithinGroup "WITHIN GROUP")
  (Whitespace " ")
  (LParen "(")
  (OrderByClause
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "name")))
  (RParen ")"))"#
  );
}

/// Oracle RATIO_TO_REPORT(col) OVER (PARTITION BY dept) window function
#[test]
fn oracle__expr__ratio_to_report__should_parse() {
  assert_expression!(
    OracleDialect,
    "RATIO_TO_REPORT(col) OVER (PARTITION BY dept)",
    r#"(WindowCallExpression
  (CallExpression
    (Identifier "RATIO_TO_REPORT")
    (LParen "(")
    (Identifier "col")
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (PartitionByClause
      (KeywordPartitionBy "PARTITION BY")
      (Whitespace " ")
      (Identifier "dept"))
    (RParen ")")))"#
  );
}

/// Oracle KURTOSIS_POP(col) Oracle statistical aggregate: parsed as CallExpression
#[test]
fn oracle__expr__kurtosis_pop__should_parse() {
  assert_expression!(
    OracleDialect,
    "KURTOSIS_POP(col)",
    r#"(CallExpression
  (Identifier "KURTOSIS_POP")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}
/// Oracle NULLIF(a, b): returns NULL if a equals b
#[test]
fn oracle__expr__nullif__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT NULLIF(a, b) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "NULLIF")
        (LParen "(")
        (KeywordA "a")
        (Comma ",")
        (Whitespace " ")
        (Identifier "b")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// Oracle COALESCE(a, b, c): returns first non-null value
#[test]
fn oracle__expr__coalesce__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT COALESCE(a, b, c) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "COALESCE")
        (LParen "(")
        (KeywordA "a")
        (Comma ",")
        (Whitespace " ")
        (Identifier "b")
        (Comma ",")
        (Whitespace " ")
        (Identifier "c")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// Oracle EXTRACT(YEAR FROM hire_date): extract date/time field
#[test]
fn oracle__expr__extract__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT EXTRACT(YEAR FROM hire_date) FROM employees",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (KeywordExtract "EXTRACT")
        (LParen "(")
        (ExtractArgumentSpecialForm
          (Identifier "YEAR")
          (Whitespace " ")
          (KeywordFrom "FROM")
          (Whitespace " ")
          (Identifier "hire_date"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "employees"))))"#
  );
}

/// Oracle TRIM(LEADING ' ' FROM col): trim with direction and character specifier
#[test]
fn oracle__expr__trim_leading_from__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT TRIM(LEADING ' ' FROM col) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (KeywordTrim "TRIM")
        (LParen "(")
        (TrimArgumentSpecialForm
          (KeywordLeading "LEADING")
          (StringLiteral
            (Whitespace " ")
            (String "' '"))
          (Whitespace " ")
          (KeywordFrom "FROM")
          (Whitespace " ")
          (Identifier "col"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
