//! Backbone parsing methods for `CREATE PACKAGE`
//!
//! Every public method here corresponds to an overrideable hook on [`DialectParser`](crate::base_dialect::DialectParser)

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::SyntaxDispatchTable;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Backbone] Parse `CREATE [1] PACKAGE [2] name [3] {AS | IS} [4] END [name] [;]`
  ///
  /// - [1] prefix modifiers, e.g `OR REPLACE`
  /// - [2] postfix modifiers, e.g `BODY`, `IF NOT EXISTS`
  /// - [3] post-name properties, e.g `AUTHID CURRENT_USER`
  /// - [4] package body items via dispatch table
  #[inline]
  pub fn parse_create_package<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordCreate | OreqlSyntaxKind::KeywordReplace
    ));
    self.eat_next_significant_token::<D>(); // CREATE / REPLACE

    // [1] prefix modifiers
    D::parse_create_package_prefix_modifier(self);

    self.expect::<D>(
      OreqlSyntaxKind::KeywordPackage,
      OreqlDiagnosticKind::ExpectedToken {
        expected: "PACKAGE",
      },
    );

    // [2] postfix modifiers (e.g BODY, IF NOT EXISTS)
    D::parse_create_package_postfix_modifier(self);

    // Package name
    D::parse_name_reference(self);

    // [3] post-name properties
    D::parse_create_package_post_name(self);

    // Expect AS or IS keyword before package body
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordAs | OreqlSyntaxKind::KeywordIs
    ) {
      self.eat_next_significant_token::<D>();
    } else {
      let peek = self.peek_next_significant_token::<D>();
      let start = peek.string.start_byte_offset;
      let end = peek.string.end_byte_offset;
      self.emit_error(
        OreqlDiagnosticKind::ExpectedOneOf {
          expected: "AS or IS",
        },
        start,
        end,
      );
    }

    // [4] package body items until END
    D::parse_create_package_body(self);

    // Expect END keyword with optional package name and semicolon
    if self.expect::<D>(
      OreqlSyntaxKind::KeywordEnd,
      OreqlDiagnosticKind::ExpectedToken { expected: "END" },
    ) {
      if self.next_significant_kind::<D>() == OreqlSyntaxKind::Identifier {
        D::parse_identifier(self);
      }
      self.eat_if::<D>(OreqlSyntaxKind::Semicolon);
    }

    self
      .builder
      .finish_node(OreqlSyntaxKind::CreatePackageStatement);
  }



  /* Config-driven positions */

  /// [Backbone] Parse prefix modifiers before `PACKAGE`, e.g `OR REPLACE`
  #[inline]
  pub fn parse_create_package_prefix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(modifiers);
  }


  /// [Backbone] Parse postfix modifiers after `PACKAGE`, e.g `BODY`, `IF NOT EXISTS`
  #[inline]
  pub fn parse_create_package_postfix_modifier<D: DialectParser>(
    &mut self,
    modifiers: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(modifiers);
  }


  /// [Backbone] Parse post-name properties before `IS | AS`
  #[inline]
  pub fn parse_create_package_post_name<D: DialectParser>(
    &mut self,
    properties: &SyntaxDispatchTable,
  ) {
    self.parse_dispatch::<D>(properties);
  }


  /// [Backbone] Parse `CREATE PACKAGE` body items using dispatch table until `END`
  #[inline]
  pub fn parse_create_package_body<D: DialectParser>(&mut self, items: &SyntaxDispatchTable) {
    // Loop over package body items until END or EOF
    loop {
      let next = self.next_significant_kind::<D>();

      // Stop at END or statement boundary
      if matches!(
        next,
        OreqlSyntaxKind::KeywordEnd
          | OreqlSyntaxKind::Eof
          | OreqlSyntaxKind::CustomStatementDelimiter
      ) {
        break;
      }

      // Skip standalone semicolons between items
      if next == OreqlSyntaxKind::Semicolon {
        self.eat_next_significant_token::<D>();
        continue;
      }

      // Dispatch to matching item handler or recover from unexpected tokens
      if let Some((entry, matched_count)) = items.match_prefix::<D>(self) {
        if let Some(parse_fn) = entry.parse_fn {
          parse_fn(self);
        } else {
          for _ in 0..matched_count {
            self.eat_next_significant_token::<D>();
          }
        }
      } else {
        let peek = self.peek_next_significant_token::<D>();
        let start = peek.string.start_byte_offset;
        let end = peek.string.end_byte_offset;
        self.emit_error(
          OreqlDiagnosticKind::UnexpectedToken,
          start,
          end,
        );
        self.consume_error_tokens_until::<D>(|kind| {
          matches!(
            kind,
            OreqlSyntaxKind::KeywordEnd | OreqlSyntaxKind::Semicolon
          )
        });
        self.eat_if::<D>(OreqlSyntaxKind::Semicolon);
      }
    }
  }



  /* Dispatch handlers */

  /// [Dispatch handler] Parse `PROCEDURE name [(params)] [IS|AS [BEGIN ... END [name]]] [;]` inside a package
  #[inline]
  pub fn parse_package_procedure_item<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordProcedure));
    self.parse_package_routine_item::<D>(
      false,
      OreqlSyntaxKind::CreateProcedureStatement,
    );
  }


  /// [Dispatch handler] Parse `FUNCTION name [(params)] [RETURN[S] type] [IS|AS [BEGIN ... END [name]]] [;]` inside a package
  #[inline]
  pub fn parse_package_function_item<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordFunction));
    self.parse_package_routine_item::<D>(
      true,
      OreqlSyntaxKind::CreateFunctionStatement,
    );
  }

  fn parse_package_routine_item<D: DialectParser>(
    &mut self,
    allow_return_type: bool,
    node_kind: OreqlSyntaxKind,
  ) {
    self.builder.start_node();

    // PROCEDURE or FUNCTION keyword and routine name
    self.eat_next_significant_token::<D>();
    D::parse_name_reference(self);

    // Optional parameter list
    if self.eat_if::<D>(OreqlSyntaxKind::LParen) {
      self.parse_create_routine_params::<D>();
      self.expect::<D>(
        OreqlSyntaxKind::RParen,
        OreqlDiagnosticKind::ExpectedToken { expected: ")" },
      );
    }

    // Optional RETURNS type (functions only)
    if allow_return_type && self.eat_if::<D>(OreqlSyntaxKind::KeywordReturns) {
      D::parse_data_type(self);
    }

    // Optional IS/AS with BEGIN...END body
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordIs | OreqlSyntaxKind::KeywordAs
    ) {
      self.eat_next_significant_token::<D>();
      if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordBegin) {
        D::parse_procedure_begin_end_block(self);
        if self.next_significant_kind::<D>() == OreqlSyntaxKind::Identifier {
          D::parse_identifier(self);
        }
      }
    }

    self.eat_if::<D>(OreqlSyntaxKind::Semicolon);
    self.builder.finish_node(node_kind);
  }
}
