//! Shared SQL clause backbone parsers (`WITH`, `FROM`, `WHERE`, `GROUP BY`, `HAVING`, `ORDER BY`, `LIMIT`, `OFFSET`, `FETCH`, `WINDOW`, `QUALIFY`, `SET`, `VALUES`, `RETURNING`).

mod handlers;

use crate::dialects::parse::DialectParser;
use crate::dialects::parse::configs::{FromTablesConfig, WithClauseConfig};
use crate::dialects::parse::context::ParserContext;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Backbone] Parse `WITH [RECURSIVE] name [(cols)] AS (query) [, ...]`
  #[inline]
  pub fn parse_with_clause<D: DialectParser>(&mut self, config: &WithClauseConfig) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordWith));
    self.eat_next_significant_token::<D>(); // WITH
    // Optional WITH modifiers (e.g. RECURSIVE)
    self.parse_repeatable_dispatch::<D>(config.with_clause_modifiers);
    // Comma-separated CTE definitions
    self.parse_cte::<D>(config);
    while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
      self.parse_cte::<D>(config);
    }
    self.builder.finish_node(OreqlSyntaxKind::WithClause);
  }

  /// Parse a single CTE: `name [(col1, col2)] [AS] (query)`
  #[inline]
  fn parse_cte<D: DialectParser>(&mut self, config: &WithClauseConfig) {
    self.builder.start_node();
    // CTE name
    D::parse_identifier(self);
    // Optional column list (when AS is optional, skip if paren starts a query)
    let paren_is_column_list = if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      if config.cte_as_required {
        true
      } else {
        let after_paren = self.get_token_index_of_nth_significant::<D>(1);
        let inner_kind = self.peek_nth_token::<D>(after_paren).kind;
        !matches!(
          inner_kind,
          OreqlSyntaxKind::KeywordSelect | OreqlSyntaxKind::KeywordWith
        )
      }
    } else {
      false
    };
    if paren_is_column_list {
      self.parse_parenthesized_column_reference_list::<D>();
    }
    // AS keyword (required or optional per dialect)
    if config.cte_as_required {
      self.expect::<D>(
        OreqlSyntaxKind::KeywordAs,
        OreqlDiagnosticKind::ExpectedToken { expected: "AS" },
      );
    } else {
      self.eat_if::<D>(OreqlSyntaxKind::KeywordAs);
    }
    // Optional per-CTE modifiers (e.g. MATERIALIZED, NOT MATERIALIZED)
    self.parse_repeatable_dispatch::<D>(config.cte_modifiers);
    // Parenthesized CTE query body
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    D::parse_dml_query_statement(self);
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self
      .builder
      .finish_node(OreqlSyntaxKind::CommonTableExpressionClause);
  }

  /// [Backbone] Parse optional `FROM table [JOIN ...] [, table ...]`
  #[inline]
  pub fn parse_from_clause<D: DialectParser>(&mut self) {
    if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordFrom) {
      return;
    }
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // FROM
    D::parse_from_tables(self);
    self.builder.finish_node(OreqlSyntaxKind::FromClause);
  }

  /// [Backbone] Parse comma-separated table expressions with optional `JOIN`s
  #[inline]
  pub fn parse_from_tables<D: DialectParser>(&mut self, config: &FromTablesConfig) {
    let join_checkpoint = self.builder.checkpoint();
    D::parse_table_expression(self);

    loop {
      let kind = self.next_significant_kind::<D>();

      if self.eat_if::<D>(OreqlSyntaxKind::Comma) {
        D::parse_table_expression(self);
        continue;
      }

      let is_join_start = kind == OreqlSyntaxKind::KeywordJoin
        || config.join_side_keywords.contains(kind)
        || config.join_kind_keywords.contains(kind)
        || config.join_method_keywords.contains(kind);

      if is_join_start {
        self.builder.start_node_at(join_checkpoint);
        // Join modifiers: [NATURAL|ASOF] [LEFT|RIGHT|FULL] [INNER|OUTER|CROSS|SEMI|ANTI] JOIN
        loop {
          let next = self.next_significant_kind::<D>();
          if config.join_method_keywords.contains(next)
            || config.join_side_keywords.contains(next)
            || config.join_kind_keywords.contains(next)
          {
            self.eat_next_significant_token::<D>();
          } else {
            break;
          }
        }
        self.eat_if::<D>(OreqlSyntaxKind::KeywordJoin);
        // Right-hand table expression
        D::parse_table_expression(self);
        // Optional ON condition or USING (columns)
        if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOn) {
          self.builder.start_node();
          self.eat_next_significant_token::<D>(); // ON
          D::parse_expression(self);
          self.builder.finish_node(OreqlSyntaxKind::JoinOnClause);
        } else if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordUsing) {
          self.builder.start_node();
          self.eat_next_significant_token::<D>(); // USING
          self.parse_parenthesized_column_reference_list::<D>();
          self.builder.finish_node(OreqlSyntaxKind::JoinUsingClause);
        }
        self.builder.finish_node(OreqlSyntaxKind::JoinExpression);
        continue;
      }

      break;
    }
  }

  /// [Backbone] Parse `WHERE condition`
  #[inline]
  pub fn parse_where_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordWhere));
    self.eat_next_significant_token::<D>(); // WHERE
    D::parse_expression(self);
    self.builder.finish_node(OreqlSyntaxKind::WhereClause);
  }

  /// [Backbone] Parse `GROUP BY [ALL|DISTINCT] item [, item] ...`
  #[inline]
  pub fn parse_group_by_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordGroupBy));
    self.eat_next_significant_token::<D>(); // GROUP BY
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordAll | OreqlSyntaxKind::KeywordDistinct
    ) {
      self.builder.start_node();
      self.eat_next_significant_token::<D>();
      self.builder.finish_node(OreqlSyntaxKind::SetQuantifier);
    }
    self.parse_group_by_item::<D>();
    while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
      self.parse_group_by_item::<D>();
    }
    self.builder.finish_node(OreqlSyntaxKind::GroupByClause);
  }

  /// Parse a single `GROUP BY` item: `ROLLUP(...)`, `CUBE(...)`, `GROUPING SETS(...)`, or expression
  #[inline]
  fn parse_group_by_item<D: DialectParser>(&mut self) {
    match self.next_significant_kind::<D>() {
      OreqlSyntaxKind::KeywordRollup => {
        self.builder.start_node();
        self.eat_next_significant_token::<D>(); // ROLLUP
        self.parse_parenthesized_expression_list::<D>();
        self.builder.finish_node(OreqlSyntaxKind::Rollup);
      }
      OreqlSyntaxKind::KeywordCube => {
        self.builder.start_node();
        self.eat_next_significant_token::<D>(); // CUBE
        self.parse_parenthesized_expression_list::<D>();
        self.builder.finish_node(OreqlSyntaxKind::Cube);
      }
      OreqlSyntaxKind::KeywordGroupingSets => {
        self.builder.start_node();
        self.eat_next_significant_token::<D>(); // GROUPING SETS
        self.parse_parenthesized_expression_list::<D>();
        self.builder.finish_node(OreqlSyntaxKind::GroupingSets);
      }
      _ => {
        D::parse_expression(self);
      }
    }
  }

  /// [Backbone] Parse `HAVING condition`
  #[inline]
  pub fn parse_having_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordHaving));
    self.eat_next_significant_token::<D>(); // HAVING
    D::parse_expression(self);
    self.builder.finish_node(OreqlSyntaxKind::HavingClause);
  }

  /// [Backbone] Parse `ORDER BY expr [ASC|DESC] [NULLS FIRST|LAST] [, ...]`
  #[inline]
  pub fn parse_order_by_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOrderBy));
    self.eat_next_significant_token::<D>(); // ORDER BY
    self.parse_order_by_item::<D>();
    while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
      self.parse_order_by_item::<D>();
    }
    self.builder.finish_node(OreqlSyntaxKind::OrderByClause);
  }

  /// Parse `expr [ASC|DESC] [NULLS FIRST|LAST]`
  #[inline]
  fn parse_order_by_item<D: DialectParser>(&mut self) {
    self.builder.start_node();
    D::parse_expression(self);
    let has_direction = matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordAsc | OreqlSyntaxKind::KeywordDesc
    );
    let has_nulls = matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordNulls
    );
    if has_direction || has_nulls {
      self.builder.start_node();
      if has_direction {
        self.eat_next_significant_token::<D>(); // ASC or DESC
      }
      if self.eat_if::<D>(OreqlSyntaxKind::KeywordNulls) {
        if matches!(
          self.next_significant_kind::<D>(),
          OreqlSyntaxKind::KeywordFirst | OreqlSyntaxKind::KeywordLast
        ) {
          self.eat_next_significant_token::<D>();
        } else {
          let peek = self.peek_next_significant_token::<D>();
          let start = peek.string.start_byte_offset;
          let end = peek.string.end_byte_offset;
          self.emit_error(
            OreqlDiagnosticKind::ExpectedToken {
              expected: "FIRST or LAST",
            },
            start,
            end,
          );
        }
      }
      self.builder.finish_node(OreqlSyntaxKind::OrderByQualifier);
    }
    self.builder.finish_node(OreqlSyntaxKind::OrderedExpression);
  }

  /// [Backbone] Parse `LIMIT count [, offset]` or `LIMIT count OFFSET offset`
  #[inline]
  pub fn parse_limit_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordLimit));
    self.eat_next_significant_token::<D>(); // LIMIT
    D::parse_expression(self);
    if self.eat_if::<D>(OreqlSyntaxKind::Comma) {
      D::parse_expression(self);
    }
    self.builder.finish_node(OreqlSyntaxKind::LimitClause);
  }

  /// [Backbone] Parse `OFFSET count [ROW|ROWS]`
  #[inline]
  pub fn parse_offset_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOffset));
    self.eat_next_significant_token::<D>(); // OFFSET
    D::parse_expression(self);
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordRow | OreqlSyntaxKind::KeywordRows
    ) {
      self.eat_next_significant_token::<D>();
    }
    self.builder.finish_node(OreqlSyntaxKind::OffsetClause);
  }

  /// [Backbone] Parse `FETCH FIRST|NEXT count ROWS|ROW ONLY`
  #[inline]
  pub fn parse_fetch_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordFetch));
    self.eat_next_significant_token::<D>(); // FETCH
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordFirst | OreqlSyntaxKind::KeywordNext
    ) {
      self.eat_next_significant_token::<D>();
    }
    D::parse_expression(self);
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordRows | OreqlSyntaxKind::KeywordRow
    ) {
      self.eat_next_significant_token::<D>();
    }
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOnly) {
      self.eat_next_significant_token::<D>();
    }
    self.builder.finish_node(OreqlSyntaxKind::FetchClause);
  }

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

  /// [Backbone] Parse a parenthesized window specification `([base_window] [PARTITION BY ...] [ORDER BY ...] [ROWS|RANGE ...])`
  #[inline]
  pub fn parse_window_specification<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    // Optional base window name: a bare identifier that is not a clause keyword
    if !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordPartitionBy
        | OreqlSyntaxKind::KeywordOrderBy
        | OreqlSyntaxKind::KeywordRows
        | OreqlSyntaxKind::KeywordRange
        | OreqlSyntaxKind::RParen
        | OreqlSyntaxKind::Eof
    ) && self.next_significant_kind::<D>() == OreqlSyntaxKind::Identifier
    {
      D::parse_identifier(self);
    }
    // Optional PARTITION BY clause
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordPartitionBy) {
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // PARTITION BY
      self.parse_comma_separated_expressions::<D>();
      self.builder.finish_node(OreqlSyntaxKind::PartitionByClause);
    }
    // Optional ORDER BY clause
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOrderBy) {
      D::parse_order_by_clause(self);
    }
    // Optional window frame: ROWS or RANGE
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordRows | OreqlSyntaxKind::KeywordRange
    ) {
      self.parse_window_frame::<D>();
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self
      .builder
      .finish_node(OreqlSyntaxKind::WindowSpecification);
  }

  /// Parse `ROWS|RANGE [BETWEEN bound AND bound | bound]`
  #[inline]
  fn parse_window_frame<D: DialectParser>(&mut self) {
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordRows | OreqlSyntaxKind::KeywordRange
    ));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // ROWS or RANGE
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

  /// [Backbone] Parse `QUALIFY condition`
  #[inline]
  pub fn parse_qualify_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordQualify));
    self.eat_next_significant_token::<D>(); // QUALIFY
    D::parse_expression(self);
    self.builder.finish_node(OreqlSyntaxKind::QualifyClause);
  }

  /// [Backbone] Parse `SET col = expr [, col = expr ...]`
  #[inline]
  pub fn parse_set_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSet));
    self.eat_next_significant_token::<D>(); // SET
    self.parse_comma_separated_expressions::<D>();
    self.builder.finish_node(OreqlSyntaxKind::SetClause);
  }

  /// Parse comma-separated assignments wrapped in a `SetClause` without a leading `SET` keyword
  #[inline]
  pub(crate) fn parse_set_assignments_node<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.parse_comma_separated_expressions::<D>();
    self.builder.finish_node(OreqlSyntaxKind::SetClause);
  }

  /// [Backbone] Parse `VALUES (expr, ...) [, (expr, ...)]` or `DEFAULT VALUES`
  #[inline]
  pub fn parse_values_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordDefault) {
      self.expect::<D>(
        OreqlSyntaxKind::KeywordValues,
        OreqlDiagnosticKind::ExpectedToken { expected: "VALUES" },
      );
    } else {
      debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordValues));
      self.eat_next_significant_token::<D>(); // VALUES
      self.parse_comma_separated_expressions::<D>();
    }
    self.builder.finish_node(OreqlSyntaxKind::ValuesClause);
  }

  /// [Backbone] Parse `RETURNING expr [AS alias] [, ...]`
  #[inline]
  pub fn parse_returning_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordReturning));
    self.eat_next_significant_token::<D>(); // RETURNING
    D::parse_select_item(self);
    while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
      D::parse_select_item(self);
    }
    self.builder.finish_node(OreqlSyntaxKind::ReturningClause);
  }

  /// Parse a parenthesized comma-separated list of column references `(col1, col2, ...)`
  #[inline]
  pub(crate) fn parse_parenthesized_column_reference_list<D: DialectParser>(&mut self) {
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen) {
      self.parse_column_reference_item::<D>();
      while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
        self.parse_column_reference_item::<D>();
      }
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
  }

  /// Parse a single identifier wrapped in a `ColumnReference` node
  #[inline]
  fn parse_column_reference_item<D: DialectParser>(&mut self) {
    self.builder.start_node();
    D::parse_identifier(self);
    self.builder.finish_node(OreqlSyntaxKind::ColumnReference);
  }
}
