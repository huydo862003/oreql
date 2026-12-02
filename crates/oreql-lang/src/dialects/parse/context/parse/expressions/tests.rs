use crate::assert_expression;

/// Number literal
#[test]
fn number_literal() {
  assert_expression!(
    "42",
    r#"(NumberLiteral
  (Number "42"))"#
  );
}

/// String literal
#[test]
fn string_literal() {
  assert_expression!(
    "'hello'",
    r#"(StringLiteral
  (String "'hello'"))"#
  );
}

/// Boolean and null literals
#[test]
fn boolean_and_null_literals() {
  assert_expression!(
    "TRUE",
    r#"(BooleanLiteral
  (KeywordTrue "TRUE"))"#
  );
  assert_expression!(
    "NULL",
    r#"(NullLiteral
  (KeywordNull "NULL"))"#
  );
}

/// Column reference with dotted parts
#[test]
fn column_reference() {
  assert_expression!(
    "a.b.c",
    r#"(ColumnReference
  (Identifier "a")
  (Dot ".")
  (Identifier "b")
  (Dot ".")
  (Identifier "c"))"#
  );
}

/// Qualified star `t.*`
#[test]
fn qualified_star() {
  assert_expression!(
    "t.*",
    r#"(QualifiedStarExpression
  (ColumnReference
    (Identifier "t")
    (Dot "."))
  (Star "*"))"#
  );
}

/// Binary expression with left associativity
#[test]
fn binary_addition_left_assoc() {
  assert_expression!(
    "a + b + c",
    r#"(BinaryExpression
  (BinaryExpression
    (ColumnReference
      (Identifier "a"))
    (Operator
      (Whitespace " ")
      (Plus "+"))
    (ColumnReference
      (Whitespace " ")
      (Identifier "b")))
  (Operator
    (Whitespace " ")
    (Plus "+"))
  (ColumnReference
    (Whitespace " ")
    (Identifier "c")))"#
  );
}

/// Multiplication binds tighter than addition
#[test]
fn precedence_mul_over_add() {
  assert_expression!(
    "a + b * c",
    r#"(BinaryExpression
  (ColumnReference
    (Identifier "a"))
  (Operator
    (Whitespace " ")
    (Plus "+"))
  (BinaryExpression
    (ColumnReference
      (Whitespace " ")
      (Identifier "b"))
    (Operator
      (Whitespace " ")
      (Star "*"))
    (ColumnReference
      (Whitespace " ")
      (Identifier "c"))))"#
  );
}

/// Unary prefix operator
#[test]
fn unary_negation() {
  assert_expression!(
    "-x",
    r#"(UnaryExpression
  (Operator
    (Minus "-"))
  (ColumnReference
    (Identifier "x")))"#
  );
}

/// NOT prefix operator
#[test]
fn not_prefix() {
  assert_expression!(
    "NOT a AND b",
    r#"(BinaryExpression
  (UnaryExpression
    (Operator
      (KeywordNot "NOT"))
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (Operator
    (Whitespace " ")
    (KeywordAnd "AND"))
  (ColumnReference
    (Whitespace " ")
    (Identifier "b")))"#
  );
}

/// Parenthesized expression
#[test]
fn parenthesized_expression() {
  assert_expression!(
    "(a + b) * c",
    r#"(BinaryExpression
  (ParenExpression
    (LParen "(")
    (BinaryExpression
      (ColumnReference
        (Identifier "a"))
      (Operator
        (Whitespace " ")
        (Plus "+"))
      (ColumnReference
        (Whitespace " ")
        (Identifier "b")))
    (RParen ")"))
  (Operator
    (Whitespace " ")
    (Star "*"))
  (ColumnReference
    (Whitespace " ")
    (Identifier "c")))"#
  );
}

/// Function call with arguments
#[test]
fn function_call() {
  assert_expression!(
    "coalesce(a, b, c)",
    r#"(FunctionCall
  (ColumnReference
    (Identifier "coalesce"))
  (LParen "(")
  (ColumnReference
    (Identifier "a"))
  (Comma ",")
  (ColumnReference
    (Whitespace " ")
    (Identifier "b"))
  (Comma ",")
  (ColumnReference
    (Whitespace " ")
    (Identifier "c"))
  (RParen ")"))"#
  );
}

/// BETWEEN expression
#[test]
fn between_expression() {
  assert_expression!(
    "x BETWEEN 1 AND 10",
    r#"(BetweenExpression
  (ColumnReference
    (Identifier "x"))
  (Whitespace " ")
  (KeywordBetween "BETWEEN")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Whitespace " ")
  (KeywordAnd "AND")
  (NumberLiteral
    (Whitespace " ")
    (Number "10")))"#
  );
}

/// IN expression with value list
#[test]
fn in_expression() {
  assert_expression!(
    "x IN (1, 2, 3)",
    r#"(InExpression
  (ColumnReference
    (Identifier "x"))
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "3"))
  (RParen ")"))"#
  );
}

/// LIKE expression with ESCAPE
#[test]
fn like_expression() {
  assert_expression!(
    "name LIKE '%test%' ESCAPE '\\'",
    r#"(LikeExpression
  (ColumnReference
    (Identifier "name"))
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%test%'"))
  (Whitespace " ")
  (KeywordEscape "ESCAPE")
  (StringLiteral
    (Whitespace " ")
    (String "'\\'")))"#
  );
}

/// IS NULL expression
#[test]
fn is_null_expression() {
  assert_expression!(
    "x IS NULL",
    r#"(IsExpression
  (ColumnReference
    (Identifier "x"))
  (Whitespace " ")
  (KeywordIs "IS")
  (NullLiteral
    (Whitespace " ")
    (KeywordNull "NULL")))"#
  );
}

/// IS NOT NULL expression
#[test]
fn is_not_null_expression() {
  assert_expression!(
    "x IS NOT NULL",
    r#"(IsExpression
  (ColumnReference
    (Identifier "x"))
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordNot "NOT")
  (NullLiteral
    (Whitespace " ")
    (KeywordNull "NULL")))"#
  );
}

/// CASE searched expression
#[test]
fn case_searched_expression() {
  assert_expression!(
    "CASE WHEN x > 0 THEN 'pos' ELSE 'neg' END",
    r#"(CaseExpression
  (KeywordCase "CASE")
  (WhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (BinaryExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "x"))
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0")))
    (Whitespace " ")
    (KeywordThen "THEN")
    (StringLiteral
      (Whitespace " ")
      (String "'pos'")))
  (ElseClause
    (Whitespace " ")
    (KeywordElse "ELSE")
    (StringLiteral
      (Whitespace " ")
      (String "'neg'")))
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

/// CAST expression
#[test]
fn cast_expression() {
  assert_expression!(
    "CAST(x AS INT)",
    r#"(CastExpression
  (KeywordCast "CAST")
  (LParen "(")
  (ColumnReference
    (Identifier "x"))
  (Whitespace " ")
  (KeywordAs "AS")
  (DataType
    (Whitespace " ")
    (KeywordInt "INT"))
  (RParen ")"))"#
  );
}

/// EXISTS expression
#[test]
fn exists_expression() {
  assert_expression!(
    "EXISTS (1)",
    r#"(ExistsExpression
  (KeywordExists "EXISTS")
  (ParenExpression
    (Whitespace " ")
    (LParen "(")
    (NumberLiteral
      (Number "1"))
    (RParen ")")))"#
  );
}

/// INTERVAL literal
#[test]
fn interval_literal() {
  assert_expression!(
    "INTERVAL '1' DAY",
    r#"(IntervalLiteral
  (KeywordInterval "INTERVAL")
  (StringLiteral
    (Whitespace " ")
    (String "'1'"))
  (Whitespace " ")
  (Identifier "DAY"))"#
  );
}

/// DATE literal
#[test]
fn date_literal() {
  assert_expression!(
    "DATE '2024-01-01'",
    r#"(DateLiteral
  (KeywordDate "DATE")
  (StringLiteral
    (Whitespace " ")
    (String "'2024-01-01'")))"#
  );
}

/// Array constructor
#[test]
fn array_constructor() {
  assert_expression!(
    "ARRAY[1, 2, 3]",
    r#"(ArrayExpression
  (KeywordArray "ARRAY")
  (LBracket "[")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "3"))
  (RBracket "]"))"#
  );
}

/// ROW constructor
#[test]
fn row_constructor() {
  assert_expression!(
    "ROW(1, 2)",
    r#"(RowExpression
  (KeywordRow "ROW")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}

/// Subscript access
#[test]
fn bracket_expression() {
  assert_expression!(
    "arr[0]",
    r#"(BracketExpression
  (ColumnReference
    (Identifier "arr"))
  (LBracket "[")
  (NumberLiteral
    (Number "0"))
  (RBracket "]"))"#
  );
}

/// Lambda expression
#[test]
fn lambda_expression() {
  assert_expression!(
    "x -> x + 1",
    r#"(LambdaExpression
  (ColumnReference
    (Identifier "x"))
  (Whitespace " ")
  (Arrow "->")
  (BinaryExpression
    (ColumnReference
      (Whitespace " ")
      (Identifier "x"))
    (Operator
      (Whitespace " ")
      (Plus "+"))
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))))"#
  );
}

/// Type cast `::` operator
#[test]
fn type_cast_operator() {
  assert_expression!(
    "x::INT",
    r#"(BinaryExpression
  (ColumnReference
    (Identifier "x"))
  (Operator
    (DColon "::"))
  (ColumnReference
    (KeywordInt "INT")))"#
  );
}

/// EXTRACT function
#[test]
fn extract_expression() {
  assert_expression!(
    "EXTRACT(YEAR FROM d)",
    r#"(ExtractExpression
  (KeywordExtract "EXTRACT")
  (LParen "(")
  (Identifier "YEAR")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (ColumnReference
    (Whitespace " ")
    (Identifier "d"))
  (RParen ")"))"#
  );
}

/// TRIM function
#[test]
fn trim_expression() {
  assert_expression!(
    "TRIM(BOTH ' ' FROM s)",
    r#"(TrimExpression
  (KeywordTrim "TRIM")
  (LParen "(")
  (KeywordBoth "BOTH")
  (StringLiteral
    (Whitespace " ")
    (String "' '"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (ColumnReference
    (Whitespace " ")
    (Identifier "s"))
  (RParen ")"))"#
  );
}

/// SUBSTRING function
#[test]
fn substring_expression() {
  assert_expression!(
    "SUBSTRING(s FROM 1 FOR 3)",
    r#"(SubstringExpression
  (KeywordSubstring "SUBSTRING")
  (LParen "(")
  (ColumnReference
    (Identifier "s"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Whitespace " ")
  (KeywordFor "FOR")
  (NumberLiteral
    (Whitespace " ")
    (Number "3"))
  (RParen ")"))"#
  );
}

/// POSITION function
#[test]
fn position_expression() {
  assert_expression!(
    "POSITION('x' IN s)",
    r#"(PositionExpression
  (KeywordPosition "POSITION")
  (LParen "(")
  (StringLiteral
    (String "'x'"))
  (Whitespace " ")
  (KeywordIn "IN")
  (ColumnReference
    (Whitespace " ")
    (Identifier "s"))
  (RParen ")"))"#
  );
}

/// Chained comparison with mixed precedence
#[test]
fn complex_precedence() {
  assert_expression!(
    "a + b > c AND d",
    r#"(BinaryExpression
  (BinaryExpression
    (BinaryExpression
      (ColumnReference
        (Identifier "a"))
      (Operator
        (Whitespace " ")
        (Plus "+"))
      (ColumnReference
        (Whitespace " ")
        (Identifier "b")))
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (ColumnReference
      (Whitespace " ")
      (Identifier "c")))
  (Operator
    (Whitespace " ")
    (KeywordAnd "AND"))
  (ColumnReference
    (Whitespace " ")
    (Identifier "d")))"#
  );
}
