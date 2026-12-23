//! Backbone parsing methods for `CREATE TYPE`
//!
//! Every public method here corresponds to an overrideable hook on [`DialectParser`](crate::base_dialect::DialectParser)

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Backbone] Parse `CREATE [1] TYPE [2] name [AS { form } | FROM base_type | (options)] [3]`
  ///
  /// - [1] prefix modifiers, e.g `OR REPLACE`
  /// - [2] postfix modifiers, e.g `IF NOT EXISTS`
  /// - [3] post-body properties
  #[inline]
  pub fn parse_create_type<D: DialectParser>(&mut self, as_forms: &SyntaxDispatchTable) {
    self.builder.start_node();
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordCreate | OreqlSyntaxKind::KeywordReplace
    ));
    // Consume `CREATE` and parse prefix modifiers
    self.eat_next_significant_token::<D>();
    D::parse_create_type_prefix_modifier(self);

    // Expect `TYPE`, parse postfix modifiers, and parse type name
    self.expect::<D>(
      OreqlSyntaxKind::KeywordType,
      OreqlDiagnosticKind::ExpectedToken { expected: "TYPE" },
    );
    D::parse_create_type_postfix_modifier(self);
    D::parse_name_reference(self);

    // Dispatch to type definition body form
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordAs) {
      // AS <form>: ENUM, RANGE, or composite (paren-delimited)
      if let Some((entry, matched_count)) = as_forms.match_prefix::<D>(self) {
        if let Some(parse_fn) = entry.parse_fn {
          parse_fn(self);
        } else {
          for _ in 0..matched_count {
            self.eat_next_significant_token::<D>();
          }
        }
      } else if D::parser_config()
        .data_type_keywords
        .contains(self.next_significant_kind::<D>())
      {
        // ISO SQL distinct type: CREATE TYPE name AS base_data_type (SQL:1999 UDT)
        D::parse_data_type(self);
      } else {
        let range = self.peek_next_significant_token::<D>().string;
        self.emit_error(
          OreqlDiagnosticKind::ExpectedOneOf {
            expected: "ENUM, RANGE, (, or data type",
          },
          range.start_byte_offset,
          range.end_byte_offset,
        );
      }
    } else if self.eat_if::<D>(OreqlSyntaxKind::KeywordFrom) {
      // T-SQL alias type: `CREATE TYPE name FROM base_type [NOT NULL | NULL]`
      D::parse_data_type(self);
      if self.eat_if::<D>(OreqlSyntaxKind::KeywordNot) {
        self.expect::<D>(
          OreqlSyntaxKind::KeywordNull,
          OreqlDiagnosticKind::ExpectedToken { expected: "NULL" },
        );
      } else {
        self.eat_if::<D>(OreqlSyntaxKind::KeywordNull);
      }
    } else if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      // PostgreSQL base type options: `CREATE TYPE name (INPUT = ..., OUTPUT = ...)`
      self.parse_parenthesized_key_value_options::<D>();
    }

    // [3] post-body properties via dispatch
    D::parse_create_type_post_body(self);

    self
      .builder
      .finish_node(OreqlSyntaxKind::CreateTypeStatement);
  }

  /* Config-driven positions */

  /// [Backbone] Parse prefix modifiers before `TYPE`, e.g `OR REPLACE`
  #[inline]
  pub fn parse_create_type_prefix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse postfix modifiers after `TYPE`, e.g `IF NOT EXISTS`
  #[inline]
  pub fn parse_create_type_postfix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(modifiers);
  }

  /// [Backbone] Parse post-body properties for `CREATE TYPE`
  #[inline]
  pub fn parse_create_type_post_body<D: DialectParser>(
    &mut self,
    properties: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(properties);
  }

  /* Helpers and dispatch handlers */

  /// Parse `(key = expr, ...)` option list used by base type and RANGE definitions
  #[inline]
  pub(crate) fn parse_parenthesized_key_value_options<D: DialectParser>(&mut self) {
    if self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    ) {
      while !self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen)
        && !self.is_at_significant_kind::<D>(OreqlSyntaxKind::Eof)
      {
        D::parse_identifier(self);
        self.expect::<D>(
          OreqlSyntaxKind::Eq,
          OreqlDiagnosticKind::ExpectedToken { expected: "=" },
        );
        D::parse_expression(self);
        if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
          break;
        }
      }
      self.expect::<D>(
        OreqlSyntaxKind::RParen,
        OreqlDiagnosticKind::ExpectedToken { expected: ")" },
      );
    }
  }

  /// [Dispatch handler] Parse `ENUM ('val1', 'val2', ...)`
  #[inline]
  pub fn parse_type_enum<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordEnum));
    self.eat_next_significant_token::<D>(); // ENUM
    if self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    ) {
      while !self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen)
        && !self.is_at_significant_kind::<D>(OreqlSyntaxKind::Eof)
      {
        self.expect::<D>(
          OreqlSyntaxKind::String,
          OreqlDiagnosticKind::ExpectedOneOf {
            expected: "string literal",
          },
        );
        if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
          break;
        }
      }
      self.expect::<D>(
        OreqlSyntaxKind::RParen,
        OreqlDiagnosticKind::ExpectedToken { expected: ")" },
      );
    }
  }

  /// [Dispatch handler] Parse `RANGE (SUBTYPE = type, ...)`
  #[inline]
  pub fn parse_type_range<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordRange));
    self.eat_next_significant_token::<D>(); // RANGE
    self.parse_parenthesized_key_value_options::<D>();
  }

  /// [Dispatch handler] Parse composite type `(field_name type, ...)`
  #[inline]
  pub fn parse_type_composite<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen));
    self.eat_next_significant_token::<D>(); // (
    while !self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen)
      && !self.is_at_significant_kind::<D>(OreqlSyntaxKind::Eof)
    {
      self.builder.start_node();
      D::parse_identifier(self);
      D::parse_data_type(self);
      self.builder.finish_node(OreqlSyntaxKind::ColumnDefinition);
      if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
  }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod tests {
  use crate::base_dialect::DialectParser;
  use crate::base_dialect::context::ParserContext;
  use crate::tests::utils::TestBaseDialect;
  use crate::{OreqlDiagnosticKind, OreqlStringPool, assert_tree};

  #[test]
  fn create_type_composite__should_parse() {
    assert_tree!(
      "CREATE TYPE point AS (x FLOAT, y FLOAT)",
      r#"(CreateTypeStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "point")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "x")
    (DataType
      (Whitespace " ")
      (KeywordFloat "FLOAT")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "y")
    (DataType
      (Whitespace " ")
      (KeywordFloat "FLOAT")))
  (RParen ")"))"#
    );
  }

  #[test]
  fn create_type_range__should_parse() {
    assert_tree!(
      "CREATE TYPE floatrange AS RANGE (SUBTYPE = FLOAT)",
      r#"(CreateTypeStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "floatrange")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordRange "RANGE")
  (Whitespace " ")
  (LParen "(")
  (Identifier "SUBTYPE")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (KeywordFloat "FLOAT")
  (RParen ")"))"#
    );
  }

  #[test]
  fn create_type_enum__should_parse() {
    assert_tree!(
      "CREATE TYPE mood AS ENUM ('sad', 'happy')",
      r#"(CreateTypeStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "mood")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordEnum "ENUM")
  (Whitespace " ")
  (LParen "(")
  (String "'sad'")
  (Comma ",")
  (Whitespace " ")
  (String "'happy'")
  (RParen ")"))"#
    );
  }

  #[test]
  fn create_type_enum_unclosed_paren__should_emit_diagnostic() {
    let pool = OreqlStringPool::new("CREATE TYPE mood AS ENUM ('sad'");
    let mut ctx = ParserContext::new(&pool);
    TestBaseDialect::parse_statement(&mut ctx);
    assert_eq!(
      ctx
        .diagnostics
        .iter()
        .map(|diag| &diag.kind)
        .collect::<Vec<_>>(),
      vec![&OreqlDiagnosticKind::ExpectedToken { expected: ")" }]
    );
  }

  #[test]
  fn create_type_tsql_alias__should_parse() {
    assert_tree!(
      "CREATE TYPE ssn FROM VARCHAR(11) NOT NULL",
      r#"(CreateTypeStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "ssn")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (DataType
    (Whitespace " ")
    (KeywordVarchar "VARCHAR")
    (DataTypeParameter
      (LParen "(")
      (NumberLiteral
        (Number "11"))
      (RParen ")")))
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordNull "NULL"))"#
    );
  }
}
