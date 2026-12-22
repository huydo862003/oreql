//! Dispatch-table handlers for table expression prefixes (`LATERAL`, `UNNEST`) and postfixes (`TABLESAMPLE`, `PIVOT`, `UNPIVOT`)

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::{SyntaxDispatchTable, SyntaxKindSet};
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

#[derive(Clone, Copy)]
pub struct TableExpressionConfig<'a> {
  pub prefixes: &'a SyntaxDispatchTable,
  pub postfixes: &'a SyntaxDispatchTable,
  pub table_alias_tokens: &'a SyntaxKindSet,
}

impl TableExpressionConfig<'static> {
  /// Construct a `TableExpressionConfig` from a dialect's parser config
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      prefixes: &config.table_expression_prefixes,
      postfixes: &config.table_expression_postfixes,
      table_alias_tokens: &config.table_alias_tokens,
    }
  }
}

impl ParserContext<'_> {
  /// [Dispatch handler] Parse `LATERAL (query)` or `LATERAL <prefix|expr>` (wired via `table_expression_prefixes`)
  pub fn parse_lateral_table_expression<D: DialectParser>(
    &mut self,
    prefixes: &SyntaxDispatchTable,
  ) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordLateral));
    self.eat_next_significant_token::<D>(); // LATERAL
    // Subquery `(query)`, nested table prefix (`UNNEST(...)`), or table-valued function expression
    if self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      self.builder.start_node();
      self.eat_next_significant_token::<D>(); // (
      D::parse_dml_query_statement(self);
      self.expect::<D>(
        OreqlSyntaxKind::RParen,
        OreqlDiagnosticKind::ExpectedToken { expected: ")" },
      );
      self
        .builder
        .finish_node(OreqlSyntaxKind::SubqueryExpression);
    } else if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordLateral)
      && let Some((entry, _)) = prefixes.match_prefix::<D>(self)
      && let Some(parse_fn) = entry.parse_fn
    {
      parse_fn(self);
    } else {
      D::parse_expression(self);
    }
    self.builder.finish_node(OreqlSyntaxKind::LateralExpression);
  }

  /// [Dispatch handler] Parse `UNNEST(expr [, expr ...])` (wired via `table_expression_prefixes`)
  pub fn parse_unnest_table_expression<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordUnnest));
    self.eat_next_significant_token::<D>(); // UNNEST
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    self.parse_comma_separated_expressions::<D>();
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self.builder.finish_node(OreqlSyntaxKind::UnnestExpression);
  }

  /* Table expression postfixes */

  /// [Dispatch handler] Parse `TABLESAMPLE [method] (expr [PERCENT|ROWS])` (wired via `table_expression_postfixes`)
  pub fn parse_table_sample_postfix<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordTableSample));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // TABLESAMPLE
    // Optional sampling method name before `(` (e.g BERNOULLI, SYSTEM)
    if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::LParen) {
      D::parse_identifier(self);
    }
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    D::parse_expression(self);
    // Optional unit (PERCENT / ROWS)
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordPercent | OreqlSyntaxKind::KeywordRows | OreqlSyntaxKind::KeywordRow
    ) {
      self.eat_next_significant_token::<D>();
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self.parse_dispatch::<D>(&D::parser_config().table_sample_post_clauses);
    self.builder.finish_node(OreqlSyntaxKind::TableSampleClause);
    self
      .builder
      .finish_node(OreqlSyntaxKind::TableSampleExpression);
  }

  /// [Dispatch handler] Parse `REPEATABLE (seed)` after `TABLESAMPLE (...)` (wired via `table_sample_post_clauses`)
  pub fn parse_table_sample_repeatable_clause<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordRepeatable));
    self.eat_next_significant_token::<D>(); // REPEATABLE
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    D::parse_expression(self);
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
  }

  /* Pivot and unpivot */

  /// [Dispatch handler] Parse `PIVOT (agg FOR col IN (...))` (wired via `table_expression_postfixes`)
  pub fn parse_pivot_postfix<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordPivot));
    self.parse_pivot_or_unpivot_body::<D>(
      OreqlSyntaxKind::PivotClause,
      OreqlSyntaxKind::PivotExpression,
    );
  }

  /// [Dispatch handler] Parse `UNPIVOT [INCLUDE|EXCLUDE NULLS] (val FOR col IN (...))` (wired via `table_expression_postfixes`)
  pub fn parse_unpivot_postfix<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordUnpivot));
    self.parse_pivot_or_unpivot_body::<D>(
      OreqlSyntaxKind::UnpivotClause,
      OreqlSyntaxKind::UnpivotExpression,
    );
  }

  /// Shared body parser for `PIVOT (...)` and `UNPIVOT [INCLUDE|EXCLUDE NULLS] (...)`
  pub(crate) fn parse_pivot_or_unpivot_body<D: DialectParser>(
    &mut self,
    clause_kind: OreqlSyntaxKind,
    expression_kind: OreqlSyntaxKind,
  ) {
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // PIVOT / UNPIVOT
    if clause_kind == OreqlSyntaxKind::UnpivotClause
      && matches!(
        self.next_significant_kind::<D>(),
        OreqlSyntaxKind::KeywordInclude | OreqlSyntaxKind::KeywordExclude
      )
    {
      self.eat_next_significant_token::<D>(); // INCLUDE / EXCLUDE
      self.expect::<D>(
        OreqlSyntaxKind::KeywordNulls,
        OreqlDiagnosticKind::ExpectedToken { expected: "NULLS" },
      );
    }
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    // Aggregate or value expression
    D::parse_expression(self);
    // FOR pivot_col IN (val1, val2, ...)
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordFor) {
      D::parse_expression(self);
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self.builder.finish_node(clause_kind);
    self.builder.finish_node(expression_kind);
  }

  /* ISO SQL temporal table queries */

  /// [Dispatch handler] Parse `FOR SYSTEM_TIME {AS OF expr | FROM e1 TO e2 | BETWEEN e1 AND e2 | ALL}` as a table postfix (`ForSystemTimeExpression` wrapping `ForSystemTimeClause`)
  pub fn parse_for_system_time_clause<D: DialectParser>(&mut self) {
    self.parse_for_system_time_clause_only::<D>();
    self
      .builder
      .finish_node(OreqlSyntaxKind::ForSystemTimeExpression);
  }

  /// Parse `FOR SYSTEM_TIME {AS OF expr | FROM e1 TO e2 | BETWEEN e1 AND e2 | ALL}` as `ForSystemTimeClause`
  pub(crate) fn parse_for_system_time_clause_only<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordFor));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // FOR
    self.eat_next_significant_token::<D>(); // SYSTEM_TIME
    match self.next_significant_kind::<D>() {
      OreqlSyntaxKind::KeywordAs => {
        // FOR SYSTEM_TIME AS OF expr: point-in-time query (ISO SQL T002)
        self.eat_next_significant_token::<D>(); // AS
        self.expect::<D>(
          OreqlSyntaxKind::KeywordOf,
          OreqlDiagnosticKind::ExpectedToken { expected: "OF" },
        );
        D::parse_expression(self);
      }
      OreqlSyntaxKind::KeywordFrom => {
        // FOR SYSTEM_TIME FROM e1 TO e2: half-open range (ISO SQL T003)
        self.eat_next_significant_token::<D>(); // FROM
        D::parse_expression(self);
        self.expect::<D>(
          OreqlSyntaxKind::KeywordTo,
          OreqlDiagnosticKind::ExpectedToken { expected: "TO" },
        );
        D::parse_expression(self);
      }
      OreqlSyntaxKind::KeywordBetween => {
        // FOR SYSTEM_TIME BETWEEN e1 AND e2: closed range (ISO SQL T003)
        self.eat_next_significant_token::<D>(); // BETWEEN
        D::parse_expression(self);
        self.expect::<D>(
          OreqlSyntaxKind::KeywordAnd,
          OreqlDiagnosticKind::ExpectedToken { expected: "AND" },
        );
        D::parse_expression(self);
      }
      OreqlSyntaxKind::KeywordAll => {
        // FOR SYSTEM_TIME ALL: all history (ISO SQL T004)
        self.eat_next_significant_token::<D>();
      }
      _ => {}
    }
    self
      .builder
      .finish_node(OreqlSyntaxKind::ForSystemTimeClause);
  }

  /* JSON table */

  /// [Dispatch handler] Parse `JSON_TABLE(doc_expr, path_expr [ON EMPTY|ERROR]* COLUMNS (col DataType [PATH path] ...))`
  pub fn parse_json_table<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordJsonTable));
    self.eat_next_significant_token::<D>(); // JSON_TABLE
    self.expect::<D>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    D::parse_expression(self); // JSON document expression
    if self.eat_if::<D>(OreqlSyntaxKind::Comma) {
      D::parse_expression(self); // Row path expression
    }
    // Optional pre-COLUMNS clauses (e.g ERROR ON ERROR / NULL ON EMPTY)
    while !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordColumns | OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
    ) {
      self.eat_next_significant_token::<D>();
    }
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordColumns) {
      self.expect::<D>(
        OreqlSyntaxKind::LParen,
        OreqlDiagnosticKind::ExpectedToken { expected: "(" },
      );
      if !self.is_at_significant_kind::<D>(OreqlSyntaxKind::RParen) {
        loop {
          self.builder.start_node();
          D::parse_identifier(self);
          D::parse_data_type(self);
          while !matches!(
            self.next_significant_kind::<D>(),
            OreqlSyntaxKind::Comma | OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
          ) {
            if self.eat_if::<D>(OreqlSyntaxKind::KeywordPath) {
              D::parse_expression(self);
            } else {
              self.eat_next_significant_token::<D>();
            }
          }
          self.builder.finish_node(OreqlSyntaxKind::ColumnDefinition);
          if !self.eat_if::<D>(OreqlSyntaxKind::Comma) {
            break;
          }
        }
      }
      self.expect::<D>(
        OreqlSyntaxKind::RParen,
        OreqlDiagnosticKind::ExpectedToken { expected: ")" },
      );
    }
    self.expect::<D>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
    self
      .builder
      .finish_node(OreqlSyntaxKind::JsonTableExpression);
  }
}
