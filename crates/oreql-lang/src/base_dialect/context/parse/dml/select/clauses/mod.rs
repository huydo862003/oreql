//! Shared SQL clause backbone parsers (`WITH`, `FROM`, `WHERE`, `GROUP BY`, `HAVING`, `ORDER BY`, `LIMIT`, `OFFSET`, `FETCH`, `WINDOW`, `QUALIFY`, `SET`, `VALUES`, `RETURNING`)

mod handlers;
mod window;

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::{SyntaxDispatchTable, SyntaxKindSet};
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

#[derive(Clone, Copy)]
pub struct FromTablesConfig<'a> {
  pub join_kind_keywords: &'a SyntaxKindSet,
  pub join_side_keywords: &'a SyntaxKindSet,
  pub join_method_keywords: &'a SyntaxKindSet,
}

impl FromTablesConfig<'static> {
  /// Construct a `FromTablesConfig` from a dialect's parser config
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      join_kind_keywords: &config.join_kind_keywords,
      join_side_keywords: &config.join_side_keywords,
      join_method_keywords: &config.join_method_keywords,
    }
  }
}

#[derive(Clone, Copy)]
pub struct WithClauseConfig<'a> {
  pub cte_as_required: bool,
  pub with_clause_modifiers: &'a SyntaxDispatchTable,
  pub cte_modifiers: &'a SyntaxDispatchTable,
  pub cte_post_query_clauses: &'a SyntaxDispatchTable,
}

impl WithClauseConfig<'static> {
  /// Construct a `WithClauseConfig` from a dialect's parser config
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      cte_as_required: config.cte_as_required,
      with_clause_modifiers: &config.with_clause_modifiers,
      cte_modifiers: &config.cte_modifiers,
      cte_post_query_clauses: &config.cte_post_query_clauses,
    }
  }
}

impl ParserContext<'_> {
  /// [Backbone] Parse `WITH [RECURSIVE] name [(cols)] AS (query) [, ...]`
  pub fn parse_with_clause<D: DialectParser>(&mut self, config: &WithClauseConfig) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordWith));
    self.eat_next_significant_token::<D>(); // WITH
    // Optional WITH modifiers (e.g RECURSIVE)
    self.parse_dispatch::<D>(config.with_clause_modifiers);
    // Comma-separated CTE definitions
    self.parse_cte::<D>(config);
    while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
      self.parse_cte::<D>(config);
    }
    self.builder.finish_node(OreqlSyntaxKind::WithClause);
  }

  /// Parse a single CTE: `name [(col1, col2)] [AS] (query)`
  pub(crate) fn parse_cte<D: DialectParser>(&mut self, config: &WithClauseConfig) {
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
    // Optional per-CTE modifiers (e.g MATERIALIZED, NOT MATERIALIZED)
    self.parse_dispatch::<D>(config.cte_modifiers);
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
    // Optional post-query CTE clauses (e.g SQL:2011 SEARCH / CYCLE)
    self.parse_dispatch::<D>(config.cte_post_query_clauses);
    self
      .builder
      .finish_node(OreqlSyntaxKind::CommonTableExpressionClause);
  }

  /// [Backbone] Parse optional `FROM table [JOIN ...] [, table ...]`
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
  pub fn parse_from_tables<D: DialectParser>(&mut self, config: &FromTablesConfig) {
    let join_checkpoint = self.builder.checkpoint();

    // Parse the first table expression
    D::parse_table_expression(self);

    loop {
      let kind = self.next_significant_kind::<D>();

      // Comma-separated table: treat as implicit cross join
      if self.eat_if::<D>(OreqlSyntaxKind::Comma) {
        D::parse_table_expression(self);
        continue;
      }

      // Check if this is a JOIN keyword or modifier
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
        if !self.eat_if::<D>(OreqlSyntaxKind::KeywordJoin) {
          self.eat_if::<D>(OreqlSyntaxKind::KeywordApply);
        }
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
  pub fn parse_where_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordWhere));
    self.eat_next_significant_token::<D>(); // WHERE
    D::parse_expression(self);
    self.builder.finish_node(OreqlSyntaxKind::WhereClause);
  }

  /// [Backbone] Parse `GROUP BY [ALL|DISTINCT] item [, item] ... [post_items]`
  pub fn parse_group_by_clause<D: DialectParser>(&mut self, post_items: &SyntaxDispatchTable) {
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
    self.parse_dispatch::<D>(post_items);
    self.builder.finish_node(OreqlSyntaxKind::GroupByClause);
  }

  /// Parse a single `GROUP BY` item: `ROLLUP(...)`, `CUBE(...)`, `GROUPING SETS(...)`, or expression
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
  pub fn parse_having_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordHaving));
    self.eat_next_significant_token::<D>(); // HAVING
    D::parse_expression(self);
    self.builder.finish_node(OreqlSyntaxKind::HavingClause);
  }

  /// [Backbone] Parse `ORDER BY expr [ASC|DESC] [NULLS FIRST|LAST] [, ...] [post_items]`
  pub fn parse_order_by_clause<D: DialectParser>(&mut self, post_items: &SyntaxDispatchTable) {
    self.builder.start_node();
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordOrderBy | OreqlSyntaxKind::KeywordOrderSiblingsBy
    ));
    self.eat_next_significant_token::<D>(); // ORDER BY
    self.parse_order_by_item::<D>();
    while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
      self.parse_order_by_item::<D>();
    }
    self.parse_dispatch::<D>(post_items);
    self.builder.finish_node(OreqlSyntaxKind::OrderByClause);
  }

  /// Parse `expr [ASC|DESC] [NULLS FIRST|LAST]`
  fn parse_order_by_item<D: DialectParser>(&mut self) {
    self.builder.start_node();
    D::parse_expression(self);
    let has_using = self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordUsing);
    let has_direction = matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordAsc | OreqlSyntaxKind::KeywordDesc
    );
    let has_nulls = matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordNulls
    );
    if has_using || has_direction || has_nulls {
      self.builder.start_node();
      if self.eat_if::<D>(OreqlSyntaxKind::KeywordUsing) {
        self.builder.start_node();
        self.eat_next_significant_token::<D>();
        self.builder.finish_node(OreqlSyntaxKind::Operator);
      } else if has_direction {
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
            OreqlDiagnosticKind::ExpectedOneOf {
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

  /// [Backbone] Parse `LIMIT count [, offset] [post_modifiers]` or `LIMIT count OFFSET offset`
  pub fn parse_limit_clause<D: DialectParser>(&mut self, post_modifiers: &SyntaxDispatchTable) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordLimit));
    self.eat_next_significant_token::<D>(); // LIMIT
    D::parse_expression(self);
    if self.eat_if::<D>(OreqlSyntaxKind::Comma) {
      D::parse_expression(self);
    }
    self.parse_dispatch::<D>(post_modifiers);
    self.builder.finish_node(OreqlSyntaxKind::LimitClause);
  }

  /// [Backbone] Parse `OFFSET count [ROW|ROWS]`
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

  /// [Backbone] Parse `FETCH {FIRST|NEXT} [count [PERCENT]] {ROW|ROWS} {ONLY | WITH TIES}`
  pub fn parse_fetch_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordFetch));
    self.eat_next_significant_token::<D>(); // FETCH

    // Expect FIRST or NEXT keyword
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordFirst | OreqlSyntaxKind::KeywordNext
    ) {
      self.eat_next_significant_token::<D>();
    } else {
      let range = self.peek_next_significant_token::<D>().string;
      self.emit_error(
        OreqlDiagnosticKind::ExpectedOneOf {
          expected: "FIRST or NEXT",
        },
        range.start_byte_offset,
        range.end_byte_offset,
      );
    }

    // Count expression is optional (e.g `FETCH FIRST ROW ONLY` means 1 row)
    if !matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordRow | OreqlSyntaxKind::KeywordRows | OreqlSyntaxKind::Eof
    ) {
      D::parse_expression(self);
      self.eat_if::<D>(OreqlSyntaxKind::KeywordPercent);
    }

    // Expect ROW or ROWS keyword
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordRows | OreqlSyntaxKind::KeywordRow
    ) {
      self.eat_next_significant_token::<D>();
    } else {
      let range = self.peek_next_significant_token::<D>().string;
      self.emit_error(
        OreqlDiagnosticKind::ExpectedOneOf {
          expected: "ROW or ROWS",
        },
        range.start_byte_offset,
        range.end_byte_offset,
      );
    }

    // Terminator: ONLY or WITH TIES
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordOnly) {
      // ONLY
    } else if self.eat_if::<D>(OreqlSyntaxKind::KeywordWith) {
      self.expect::<D>(
        OreqlSyntaxKind::KeywordTies,
        OreqlDiagnosticKind::ExpectedToken { expected: "TIES" },
      );
    } else {
      let range = self.peek_next_significant_token::<D>().string;
      self.emit_error(
        OreqlDiagnosticKind::ExpectedOneOf {
          expected: "ONLY or WITH TIES",
        },
        range.start_byte_offset,
        range.end_byte_offset,
      );
    }
    self.builder.finish_node(OreqlSyntaxKind::FetchClause);
  }

  /// [Backbone] Parse `QUALIFY condition`
  pub fn parse_qualify_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordQualify));
    self.eat_next_significant_token::<D>(); // QUALIFY
    D::parse_expression(self);
    self.builder.finish_node(OreqlSyntaxKind::QualifyClause);
  }

  /// [Backbone] Parse `SET col = expr [, col = expr ...]`
  pub fn parse_set_clause<D: DialectParser>(&mut self) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSet));
    self.eat_next_significant_token::<D>(); // SET
    self.parse_comma_separated_expressions::<D>();
    self.builder.finish_node(OreqlSyntaxKind::SetClause);
  }

  /// Parse comma-separated assignments wrapped in a `SetClause` without a leading `SET` keyword
  pub(crate) fn parse_set_assignments_node<D: DialectParser>(&mut self) {
    self.builder.start_node();
    self.parse_comma_separated_expressions::<D>();
    self.builder.finish_node(OreqlSyntaxKind::SetClause);
  }

  /// [Backbone] Parse `VALUES (expr, ...) [, (expr, ...)]` or `DEFAULT VALUES`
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
  pub fn parse_returning_clause<D: DialectParser>(&mut self, post_clauses: &SyntaxDispatchTable) {
    self.builder.start_node();
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordReturning));
    self.eat_next_significant_token::<D>(); // RETURNING
    D::parse_select_item(self);
    while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
      D::parse_select_item(self);
    }
    self.builder.finish_node(OreqlSyntaxKind::ReturningClause);
    self.parse_dispatch::<D>(post_clauses);
  }

  /// Parse a parenthesized comma-separated list of column references `(col1, col2, ...)`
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

  /// Parse a single identifier in a column list (e.g `GROUP BY`, `ORDER BY`, `PARTITION BY`)
  fn parse_column_reference_item<D: DialectParser>(&mut self) {
    D::parse_identifier(self);
  }

  /// [Dispatch handler] Parse `[NOT] MATERIALIZED` CTE hint clause (PostgreSQL, SQLite)
  pub fn parse_materialized_clause<D: DialectParser>(&mut self) {
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordMaterialized | OreqlSyntaxKind::KeywordNot
    ));
    self.builder.start_node();
    self.eat_if::<D>(OreqlSyntaxKind::KeywordNot); // NOT (optional)
    self.eat_next_significant_token::<D>(); // MATERIALIZED
    self
      .builder
      .finish_node(OreqlSyntaxKind::MaterializedClause);
  }

  /// [Backbone] Parse CTE `SEARCH { BREADTH | DEPTH } FIRST BY col [, ...] SET seq_col` clause
  pub fn parse_cte_search_clause<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordSearch));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // SEARCH
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordBreadth | OreqlSyntaxKind::KeywordDepth
    ) {
      self.eat_next_significant_token::<D>();
    }
    self.expect::<D>(
      OreqlSyntaxKind::KeywordFirst,
      OreqlDiagnosticKind::ExpectedToken { expected: "FIRST" },
    );
    self.expect::<D>(
      OreqlSyntaxKind::KeywordBy,
      OreqlDiagnosticKind::ExpectedToken { expected: "BY" },
    );
    self.parse_column_reference_item::<D>();
    while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
      self.parse_column_reference_item::<D>();
    }
    self.expect::<D>(
      OreqlSyntaxKind::KeywordSet,
      OreqlDiagnosticKind::ExpectedToken { expected: "SET" },
    );
    self.parse_column_reference_item::<D>();
    self.builder.finish_node(OreqlSyntaxKind::CteSearchClause);
  }

  /// [Backbone] Parse CTE `CYCLE col [, ...] SET mark_col [TO val DEFAULT val] USING path_col` clause
  pub fn parse_cte_cycle_clause<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordCycle));
    self.builder.start_node();
    self.eat_next_significant_token::<D>(); // CYCLE
    self.parse_column_reference_item::<D>();
    while self.eat_if::<D>(OreqlSyntaxKind::Comma) {
      self.parse_column_reference_item::<D>();
    }
    self.expect::<D>(
      OreqlSyntaxKind::KeywordSet,
      OreqlDiagnosticKind::ExpectedToken { expected: "SET" },
    );
    self.parse_column_reference_item::<D>();
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordTo) {
      D::parse_expression(self);
      self.expect::<D>(
        OreqlSyntaxKind::KeywordDefault,
        OreqlDiagnosticKind::ExpectedToken {
          expected: "DEFAULT",
        },
      );
      D::parse_expression(self);
    }
    if self.eat_if::<D>(OreqlSyntaxKind::KeywordUsing) {
      self.parse_column_reference_item::<D>();
    }
    self.builder.finish_node(OreqlSyntaxKind::CteCycleClause);
  }
}
