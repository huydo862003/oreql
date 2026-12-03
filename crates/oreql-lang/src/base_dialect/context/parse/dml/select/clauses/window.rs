//! Window clause and frame specification parsers (`WINDOW`, `OVER (...)`, `ROWS|RANGE|GROUPS`, `EXCLUDE`)

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Backbone] Parse `WINDOW name AS (window_spec) [, name AS (window_spec)] ...`
  #[inline]
  pub fn parse_window_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordWindow));
    self.eat_next_significant_token::<D>(); // WINDOW
    self.parse_window_definition::<D>();
    while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
      self.parse_window_definition::<D>();
    }
    self.builder.finish_node(OreqlSyntaxKind::WindowClause);
  }

  /// Parse a single window definition: `name AS (window_spec)`
  #[inline]
  fn parse_window_definition<D: DialectParser>(&mut self) {
    self.builder.start_node();
    D::parse_identifier(self);
    self.expect::<D>(
      OreqlSyntaxKind::KeywordAs,
      OreqlDiagnosticKind::ExpectedToken { expected: "AS" },
    );
    D::parse_window_specification(self);
    self.builder.finish_node(OreqlSyntaxKind::WindowDefinition);
  }

  /// [Backbone] Parse a parenthesized window specification `([base_window] [PARTITION BY ...] [ORDER BY ...] [ROWS|RANGE|GROUPS ...])`
  #[inline]
  pub fn parse_window_specification<D: DialectParser>(&mut self) {
    self.builder.start_node();
    // Expect opening `(`
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    // Parse optional base window name identifier
    if !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordPartitionBy
        | OreqlSyntaxKind::KeywordOrderBy
        | OreqlSyntaxKind::KeywordRows
        | OreqlSyntaxKind::KeywordRange
        | OreqlSyntaxKind::KeywordGroups
        | OreqlSyntaxKind::RParen
        | OreqlSyntaxKind::Eof
    ) && self.next_significant_kind::<D>() == OreqlSyntaxKind::Identifier
    {
      D::parse_identifier(self);
    }
    // Parse optional `PARTITION BY` clause
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordPartitionBy) {
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // PARTITION BY
      self.parse_comma_separated_expressions::<D>();
      self.builder.finish_node(OreqlSyntaxKind::PartitionByClause);
    }
    // Parse optional `ORDER BY` clause
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOrderBy) {
      D::parse_order_by_clause(self);
    }
    // Parse optional window frame (`ROWS`, `RANGE`, or `GROUPS`)
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordRows | OreqlSyntaxKind::KeywordRange | OreqlSyntaxKind::KeywordGroups
    ) {
      self.parse_window_frame::<D>();
    }
    // Expect closing `)`
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self
      .builder
      .finish_node(OreqlSyntaxKind::WindowSpecification);
  }

  /// Parse `ROWS|RANGE|GROUPS [BETWEEN bound AND bound | bound] [EXCLUDE ...]`
  #[inline]
  fn parse_window_frame<D: DialectParser>(&mut self) {
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordRows | OreqlSyntaxKind::KeywordRange | OreqlSyntaxKind::KeywordGroups
    ));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // ROWS, RANGE, or GROUPS
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordBetween) {
      self.parse_window_frame_bound::<D>();
      self.expect::<D>(
        OreqlSyntaxKind::KeywordAnd,
        OreqlDiagnosticKind::ExpectedToken { expected: "AND" },
      );
      self.parse_window_frame_bound::<D>();
    } else {
      self.parse_window_frame_bound::<D>();
    }
    // Optional EXCLUDE clause: CURRENT ROW | GROUP | TIES | NO OTHERS
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordExclude) {
      self.builder.start_node();
      let (kind, text_ref) = {
        let peek = self.peek_next_significant_token::<D>();
        (peek.kind, peek.string)
      };
      if kind == OreqlSyntaxKind::KeywordCurrentRow {
        self.eat_next_significant_token::<D>();
      } else if kind == OreqlSyntaxKind::KeywordNo {
        self.eat_next_significant_token::<D>(); // NO
        let (next_kind, next_text) = {
          let next = self.peek_next_significant_token::<D>();
          (next.kind, next.string)
        };
        if next_kind == OreqlSyntaxKind::Identifier
          && next_text
            .get(self.string_pool)
            .eq_ignore_ascii_case(b"OTHERS")
        {
          self.eat_next_significant_token::<D>(); // OTHERS
        } else {
          self.emit_error(
            OreqlDiagnosticKind::ExpectedToken { expected: "OTHERS" },
            next_text.start_byte_offset,
            next_text.end_byte_offset,
          );
        }
      } else if kind == OreqlSyntaxKind::KeywordTies
        || (kind == OreqlSyntaxKind::Identifier
          && text_ref
            .get(self.string_pool)
            .eq_ignore_ascii_case(b"GROUP"))
      {
        self.eat_next_significant_token::<D>(); // GROUP or TIES
      } else {
        self.emit_error(
          OreqlDiagnosticKind::ExpectedOneOf {
            expected: "CURRENT ROW, GROUP, TIES, or NO OTHERS",
          },
          text_ref.start_byte_offset,
          text_ref.end_byte_offset,
        );
      }
      self.builder.finish_node(OreqlSyntaxKind::WindowExclude);
    }
    self.builder.finish_node(OreqlSyntaxKind::WindowFrame);
  }

  /// Parse a single window frame bound: `UNBOUNDED PRECEDING`, `CURRENT ROW`, `N PRECEDING`, `N FOLLOWING`
  #[inline]
  fn parse_window_frame_bound<D: DialectParser>(&mut self) {
    self.builder.start_node();
    let kind = self.next_significant_kind::<D>();
    if kind == OreqlSyntaxKind::KeywordCurrentRow {
      self.eat_next_significant_token::<D>();
    } else if kind == OreqlSyntaxKind::KeywordUnbounded {
      self.eat_next_significant_token::<D>(); // UNBOUNDED
      if matches!(
        self.next_significant_kind::<D>(),
        OreqlSyntaxKind::KeywordPreceding | OreqlSyntaxKind::KeywordFollowing
      ) {
        self.eat_next_significant_token::<D>(); // PRECEDING or FOLLOWING
      } else {
        let range = self.peek_next_significant_token::<D>().string;
        self.emit_error(
          OreqlDiagnosticKind::ExpectedOneOf {
            expected: "PRECEDING or FOLLOWING",
          },
          range.start_byte_offset,
          range.end_byte_offset,
        );
      }
    } else {
      D::parse_expression(self);
      if matches!(
        self.next_significant_kind::<D>(),
        OreqlSyntaxKind::KeywordPreceding | OreqlSyntaxKind::KeywordFollowing
      ) {
        self.eat_next_significant_token::<D>(); // PRECEDING or FOLLOWING
      }
    }
    self.builder.finish_node(OreqlSyntaxKind::WindowFrameBound);
  }
}
