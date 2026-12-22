use super::*;

/// Oracle REMAINDER(n1, n2) function
#[test]
fn oracle__expressions__remainder__should_parse() {
  assert_expression!(
    OracleDialect,
    "REMAINDER(10, 3)",
    r#"(CallExpression
  (Identifier "REMAINDER")
  (LParen "(")
  (NumberLiteral
    (Number "10"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "3"))
  (RParen ")"))"#
  );
}

/// Oracle SYS_CONTEXT(ns, param) function
#[test]
fn oracle__expressions__sys_context__should_parse() {
  assert_expression!(
    OracleDialect,
    "SYS_CONTEXT('USERENV', 'SESSION_USER')",
    r#"(CallExpression
  (Identifier "SYS_CONTEXT")
  (LParen "(")
  (StringLiteral
    (String "'USERENV'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'SESSION_USER'"))
  (RParen ")"))"#
  );
}

/// Oracle ORA_HASH(expr, buckets, seed) hash function
#[test]
fn oracle__expressions__ora_hash__should_parse() {
  assert_expression!(
    OracleDialect,
    "ORA_HASH(col, 1024, 0)",
    r#"(CallExpression
  (Identifier "ORA_HASH")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1024"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}

/// Oracle DUMP(expr) internal representation
#[test]
fn oracle__expressions__dump__should_parse() {
  assert_expression!(
    OracleDialect,
    "DUMP(col)",
    r#"(CallExpression
  (Identifier "DUMP")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Oracle VSIZE(expr) byte size
#[test]
fn oracle__expressions__vsize__should_parse() {
  assert_expression!(
    OracleDialect,
    "VSIZE(col)",
    r#"(CallExpression
  (Identifier "VSIZE")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Oracle LNNVL(cond) NULL-safe NOT condition
#[test]
fn oracle__expressions__lnnvl__should_parse() {
  assert_expression!(
    OracleDialect,
    "LNNVL(a > b)",
    r#"(CallExpression
  (Identifier "LNNVL")
  (LParen "(")
  (BinaryExpression
    (KeywordA "a")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (Whitespace " ")
    (Identifier "b"))
  (RParen ")"))"#
  );
}

/// Oracle CHARTOROWID / ROWIDTOCHAR conversion functions
#[test]
fn oracle__expressions__rowid_conversions__should_parse() {
  assert_expression!(
    OracleDialect,
    "CHARTOROWID('AAAA..')",
    r#"(CallExpression
  (Identifier "CHARTOROWID")
  (LParen "(")
  (StringLiteral
    (String "'AAAA..'"))
  (RParen ")"))"#
  );
}

/// Oracle STANDARD_HASH(expr, algo) hash function
#[test]
fn oracle__expressions__standard_hash__should_parse() {
  assert_expression!(
    OracleDialect,
    "STANDARD_HASH(col, 'SHA256')",
    r#"(CallExpression
  (Identifier "STANDARD_HASH")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'SHA256'"))
  (RParen ")"))"#
  );
}

/// Oracle SCN_TO_TIMESTAMP(scn): convert SCN to timestamp
#[test]
fn oracle__expressions__scn_to_timestamp__should_parse() {
  assert_expression!(
    OracleDialect,
    "SCN_TO_TIMESTAMP(1234567)",
    r#"(CallExpression
  (Identifier "SCN_TO_TIMESTAMP")
  (LParen "(")
  (NumberLiteral
    (Number "1234567"))
  (RParen ")"))"#
  );
}

/// Oracle BIT_AND_AGG / BIT_OR_AGG / BIT_XOR_AGG bitwise aggregate extensions
#[test]
fn oracle__expressions__bit_agg__should_parse() {
  assert_expression!(
    OracleDialect,
    "BIT_AND_AGG(col)",
    r#"(CallExpression
  (Identifier "BIT_AND_AGG")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

/// Oracle TREAT(expr AS type): object type narrowing (like CAST for object types)
#[test]
fn oracle__expressions__treat__should_parse() {
  assert_expression!(
    OracleDialect,
    "TREAT(e AS employee_t)",
    r#"(CallExpression
  (KeywordTreat "TREAT")
  (LParen "(")
  (CastArgumentSpecialForm
    (Identifier "e")
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (Identifier "employee_t")))
  (RParen ")"))"#
  );
}

/// Oracle VALIDATE_CONVERSION('123' AS NUMBER): conversion validation
#[test]
fn oracle__expressions__validate_conversion__should_parse() {
  assert_expression!(
    OracleDialect,
    "VALIDATE_CONVERSION('123' AS NUMBER)",
    r#"(CallExpression
  (KeywordValidateConversion "VALIDATE_CONVERSION")
  (LParen "(")
  (CastArgumentSpecialForm
    (StringLiteral
      (String "'123'"))
    (Whitespace " ")
    (KeywordAs "AS")
    (DataType
      (Whitespace " ")
      (KeywordNumber "NUMBER")))
  (RParen ")"))"#
  );
}

/// Oracle TRANSLATE(col USING CHAR_CS): charset translation form
#[test]
fn oracle__expressions__translate_using__should_parse() {
  assert_expression!(
    OracleDialect,
    "TRANSLATE(col USING CHAR_CS)",
    r#"(CallExpression
  (KeywordTranslate "TRANSLATE")
  (LParen "(")
  (Identifier "col")
  (Whitespace " ")
  (KeywordUsing "USING")
  (Whitespace " ")
  (Identifier "CHAR_CS")
  (RParen ")"))"#
  );
}

/// Oracle TRANSLATE(str, from_chars, to_chars): standard 3-arg form
#[test]
fn oracle__expressions__translate_3arg__should_parse() {
  assert_expression!(
    OracleDialect,
    "TRANSLATE(col, 'abc', 'ABC')",
    r#"(CallExpression
  (KeywordTranslate "TRANSLATE")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'abc'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'ABC'"))
  (RParen ")"))"#
  );
}

/// Oracle XMLELEMENT(NAME foo, 'bar'): XML element builder
#[test]
fn oracle__expressions__xmlelement_name__should_parse() {
  assert_expression!(
    OracleDialect,
    "XMLELEMENT(NAME foo, 'bar')",
    r#"(CallExpression
  (KeywordXmlelement "XMLELEMENT")
  (LParen "(")
  (Identifier "NAME")
  (Whitespace " ")
  (Identifier "foo")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'bar'"))
  (RParen ")"))"#
  );
}

/// Oracle LEAST(v1, v2, ...) / GREATEST(v1, v2, ...): min/max of list
#[test]
fn oracle__expressions__least_greatest__should_parse() {
  assert_expression!(
    OracleDialect,
    "LEAST(a, b, c)",
    r#"(CallExpression
  (Identifier "LEAST")
  (LParen "(")
  (KeywordA "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (Whitespace " ")
  (Identifier "c")
  (RParen ")"))"#
  );
}

/// Oracle `XMLAGG(XMLELEMENT(NAME emp, ename) ORDER BY ename).GETCLOBVAL()` XML aggregation
///
/// Parses correctly: XMLAGG with ORDER BY inside and method chain are recognized
#[test]
fn oracle__xmlagg_xmlelement_order_by__should_parse() {
  assert_expression!(
    OracleDialect,
    "XMLAGG(XMLELEMENT(NAME emp, ename) ORDER BY ename).GETCLOBVAL()",
    r#"(CallExpression
  (DotExpression
    (CallExpression
      (Identifier "XMLAGG")
      (LParen "(")
      (CallExpression
        (KeywordXmlelement "XMLELEMENT")
        (LParen "(")
        (Identifier "NAME")
        (Whitespace " ")
        (Identifier "emp")
        (Comma ",")
        (Whitespace " ")
        (Identifier "ename")
        (RParen ")"))
      (OrderByClause
        (Whitespace " ")
        (KeywordOrderBy "ORDER BY")
        (OrderedExpression
          (Whitespace " ")
          (Identifier "ename")))
      (RParen ")"))
    (Dot ".")
    (Identifier "GETCLOBVAL"))
  (LParen "(")
  (RParen ")"))"#
  );
}

/// Oracle `XMLQUERY(xquery PASSING col RETURNING CONTENT)` XQuery expression
#[test]
fn oracle__xmlquery_passing_returning__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT XMLQUERY('/emp/name' PASSING xmlcol RETURNING CONTENT) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (KeywordXmlquery "XMLQUERY")
        (LParen "(")
        (StringLiteral
          (String "'/emp/name'"))
        (Whitespace " ")
        (KeywordPassing "PASSING")
        (Whitespace " ")
        (Identifier "xmlcol")
        (Whitespace " ")
        (KeywordReturning "RETURNING")
        (Whitespace " ")
        (Identifier "CONTENT")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
