use crate::OreqlSyntaxKind;
use crate::dialects::parse::DialectParser;
use crate::dialects::parse::parser_config::CtasSupport;
use crate::types::{
  DispatchTable, InfixOperator, PostfixOperator, PrefixOperator, SyntaxDispatchTable,
  SyntaxKindMap, SyntaxKindSet,
};

/* Backbone configs */

pub struct IdentifierConfig<'a> {
  pub allowed_unquoted: &'a SyntaxKindSet,
}

pub struct DataTypeConfig<'a> {
  pub data_type_keywords: &'a SyntaxKindSet,
  pub nested_type_keywords: &'a SyntaxKindSet,
  pub allowed_unquoted: &'a SyntaxKindSet,
}

#[derive(Clone, Copy)]
pub struct SelectItemConfig<'a> {
  pub table_alias_tokens: &'a SyntaxKindSet,
  pub star_modifiers: &'a SyntaxDispatchTable,
}

impl SelectItemConfig<'static> {
  /// Construct a `SelectItemConfig` from a dialect's parser config
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      table_alias_tokens: &config.table_alias_tokens,
      star_modifiers: &config.select_star_modifiers,
    }
  }
}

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
}

impl WithClauseConfig<'static> {
  /// Construct a `WithClauseConfig` from a dialect's parser config
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      cte_as_required: config.cte_as_required,
      with_clause_modifiers: &config.with_clause_modifiers,
      cte_modifiers: &config.cte_modifiers,
    }
  }
}

#[derive(Clone, Copy)]
pub struct InsertConfig<'a> {
  pub modifiers: &'a SyntaxDispatchTable,
  pub pre_body_clauses: &'a SyntaxDispatchTable,
  pub body_clauses: &'a SyntaxDispatchTable,
  pub post_body_clauses: &'a SyntaxDispatchTable,
}

impl InsertConfig<'static> {
  /// Construct an `InsertConfig` from a dialect's parser config
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      modifiers: &config.insert_modifiers,
      pre_body_clauses: &config.insert_pre_body_clauses,
      body_clauses: &config.insert_body_clauses,
      post_body_clauses: &config.insert_post_body_clauses,
    }
  }
}

#[derive(Clone, Copy)]
pub struct UpdateConfig<'a> {
  pub modifiers: &'a SyntaxDispatchTable,
  pub post_set_clauses: &'a SyntaxDispatchTable,
}

impl UpdateConfig<'static> {
  /// Construct an `UpdateConfig` from a dialect's parser config
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      modifiers: &config.update_modifiers,
      post_set_clauses: &config.update_post_set_clauses,
    }
  }
}

#[derive(Clone, Copy)]
pub struct DeleteConfig<'a> {
  pub modifiers: &'a SyntaxDispatchTable,
  pub from_modifiers: &'a SyntaxDispatchTable,
  pub post_from_clauses: &'a SyntaxDispatchTable,
}

impl DeleteConfig<'static> {
  /// Construct a `DeleteConfig` from a dialect's parser config
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      modifiers: &config.delete_modifiers,
      from_modifiers: &config.delete_from_modifiers,
      post_from_clauses: &config.delete_post_from_clauses,
    }
  }
}

#[derive(Clone, Copy)]
pub struct MergeConfig<'a> {
  pub when_actions: &'a SyntaxDispatchTable,
  pub post_when_clauses: &'a SyntaxDispatchTable,
}

impl MergeConfig<'static> {
  /// Construct a `MergeConfig` from a dialect's parser config
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      when_actions: &config.merge_when_actions,
      post_when_clauses: &config.merge_post_when_clauses,
    }
  }
}

#[derive(Clone, Copy)]
pub struct WithStatementConfig<'a> {
  pub select_post_from_clauses: &'a SyntaxDispatchTable,
  pub set_operation_post_clauses: &'a SyntaxDispatchTable,
  pub insert: InsertConfig<'a>,
  pub update: UpdateConfig<'a>,
  pub delete: DeleteConfig<'a>,
  pub merge: MergeConfig<'a>,
}

impl WithStatementConfig<'static> {
  /// Construct a `WithStatementConfig` from a dialect's parser config
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      select_post_from_clauses: &config.select_post_from_clauses,
      set_operation_post_clauses: &config.set_operation_post_clauses,
      insert: InsertConfig::from_dialect::<D>(),
      update: UpdateConfig::from_dialect::<D>(),
      delete: DeleteConfig::from_dialect::<D>(),
      merge: MergeConfig::from_dialect::<D>(),
    }
  }
}

pub struct CreateTableConfig<'a> {
  pub ctas_support: CtasSupport,
  pub as_clauses: &'a SyntaxDispatchTable,
}

pub struct CreateTableSchemaConfig<'a> {
  pub ctas_support: CtasSupport,
  pub as_clauses: &'a SyntaxDispatchTable,
  pub table_constraints: &'a SyntaxDispatchTable,
}

pub struct ExpressionConfig<'a> {
  pub infix_operators: &'a DispatchTable<InfixOperator>,
  pub prefix_operators: &'a SyntaxKindMap<PrefixOperator>,
  pub postfix_operators: &'a SyntaxKindMap<PostfixOperator>,
  pub prefix_atoms: &'a DispatchTable<PrefixOperator>,
  pub function_tokens: &'a SyntaxKindSet,
  pub allowed_no_paren_function_tokens: &'a SyntaxKindSet,
  pub data_type_keywords: &'a SyntaxKindSet,
  pub allowed_unquoted: &'a SyntaxKindSet,
}

impl ExpressionConfig<'static> {
  pub fn from_dialect<D: DialectParser>() -> Self {
    let config = D::parser_config();
    Self {
      infix_operators: &config.infix_operators,
      prefix_operators: &config.prefix_operator_precedence,
      postfix_operators: &config.postfix_operator_precedence,
      prefix_atoms: &config.expression_prefix_atoms,
      function_tokens: &config.function_tokens,
      allowed_no_paren_function_tokens: &config.allowed_no_paren_function_tokens,
      data_type_keywords: &config.data_type_keywords,
      allowed_unquoted: &config.allowed_unquoted_identifier_tokens,
    }
  }
}

/* Dispatch-handler configs */

pub struct ColumnGeneratedConstraintConfig<'a> {
  pub storage_keywords: &'a [OreqlSyntaxKind],
}

/// How `=` is handled between a table property keyword prefix and its value
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropertyEquals {
  /// No `=` is consumed
  None,
  /// Optional `=` is consumed if present
  Optional,
}

/// Value shape parsed after a table property keyword prefix
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropertyValue {
  /// Keyword-only property with no value, e.g `STRICT`, `WITHOUT ROWID`
  None,
  /// Single expression, e.g `ENGINE = InnoDB`, `LOCATION '/path'`, `WITH (...)`
  Expression,
  /// Comma-separated expression list, e.g `PARTITION BY a, b`
  ExpressionList,
  /// Single identifier, e.g `TABLESPACE ts`, `USING btree`, `ROW_FORMAT = DYNAMIC`
  Identifier,
}

/// Config for [`ParserContext::parse_table_property`](crate::dialects::parse::ParserContext::parse_table_property)
#[derive(Debug, Clone, Copy)]
pub struct TablePropertyConfig {
  pub node_kind: OreqlSyntaxKind,
  pub prefix_tokens: usize,
  pub equals: PropertyEquals,
  pub value: PropertyValue,
}

impl TablePropertyConfig {
  pub const fn expr(
    node_kind: OreqlSyntaxKind,
    prefix_tokens: usize,
    equals: PropertyEquals,
  ) -> Self {
    Self {
      node_kind,
      prefix_tokens,
      equals,
      value: PropertyValue::Expression,
    }
  }

  pub const fn expr_list(node_kind: OreqlSyntaxKind, prefix_tokens: usize) -> Self {
    Self {
      node_kind,
      prefix_tokens,
      equals: PropertyEquals::None,
      value: PropertyValue::ExpressionList,
    }
  }

  pub const fn ident(
    node_kind: OreqlSyntaxKind,
    prefix_tokens: usize,
    equals: PropertyEquals,
  ) -> Self {
    Self {
      node_kind,
      prefix_tokens,
      equals,
      value: PropertyValue::Identifier,
    }
  }

  pub const fn flag(node_kind: OreqlSyntaxKind, prefix_tokens: usize) -> Self {
    Self {
      node_kind,
      prefix_tokens,
      equals: PropertyEquals::None,
      value: PropertyValue::None,
    }
  }
}

/// Value shape parsed after a column constraint keyword prefix
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnConstraintValue {
  /// Keyword-only constraint, e.g `NOT NULL`, `NULL`, `AUTO_INCREMENT`, `VISIBLE`
  None,
  /// Single expression, e.g `DEFAULT 0`, `CHECK (x > 0)`, `COMMENT 'hi'`, `OPTIONS (...)`
  Expression,
  /// Single identifier, e.g `COLLATE utf8mb4`, `CHARACTER SET utf8`
  Identifier,
}

/// Config for [`ParserContext::parse_simple_column_constraint`](crate::dialects::parse::ParserContext::parse_simple_column_constraint)
#[derive(Clone, Copy)]
pub struct ColumnConstraintConfig<'a> {
  pub node_kind: OreqlSyntaxKind,
  pub prefix_tokens: usize,
  pub value: ColumnConstraintValue,
  pub constraint_modifiers: Option<&'a SyntaxDispatchTable>,
}

impl<'a> ColumnConstraintConfig<'a> {
  pub const fn flag(
    node_kind: OreqlSyntaxKind,
    prefix_tokens: usize,
    constraint_modifiers: Option<&'a SyntaxDispatchTable>,
  ) -> Self {
    Self {
      node_kind,
      prefix_tokens,
      value: ColumnConstraintValue::None,
      constraint_modifiers,
    }
  }

  pub const fn expr(
    node_kind: OreqlSyntaxKind,
    prefix_tokens: usize,
    constraint_modifiers: Option<&'a SyntaxDispatchTable>,
  ) -> Self {
    Self {
      node_kind,
      prefix_tokens,
      value: ColumnConstraintValue::Expression,
      constraint_modifiers,
    }
  }

  pub const fn ident(node_kind: OreqlSyntaxKind, prefix_tokens: usize) -> Self {
    Self {
      node_kind,
      prefix_tokens,
      value: ColumnConstraintValue::Identifier,
      constraint_modifiers: None,
    }
  }
}

// Feature-flag handler configs

/// Shared feature flags for key/index constraints (`PRIMARY KEY`, `UNIQUE`, `FOREIGN KEY`, `INDEX`)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KeyConstraintFeatures(u8);

impl KeyConstraintFeatures {
  pub const NONE: Self = Self(0);
  /// Allow `ASC | DESC` on inline `PRIMARY KEY`
  pub const SORT_ORDER: Self = Self(1 << 0);
  /// Allow `USING <method>`
  pub const USING_METHOD: Self = Self(1 << 1);
  /// Allow `INCLUDE (<cols>)`
  pub const INCLUDE_COLUMNS: Self = Self(1 << 2);
  /// Allow `NULLS [NOT] DISTINCT` on `UNIQUE`
  pub const NULLS_DISTINCT: Self = Self(1 << 3);
  /// Allow `UNIQUE KEY` / `UNIQUE INDEX`
  pub const KEY_OR_INDEX: Self = Self(1 << 4);
  /// Allow inline MySQL constraint/index name before `(`
  pub const INLINE_NAME: Self = Self(1 << 5);
  pub const ALL: Self = Self(
    Self::SORT_ORDER.0
      | Self::USING_METHOD.0
      | Self::INCLUDE_COLUMNS.0
      | Self::NULLS_DISTINCT.0
      | Self::KEY_OR_INDEX.0
      | Self::INLINE_NAME.0,
  );

  #[inline]
  pub const fn contains(self, other: Self) -> bool {
    (self.0 & other.0) == other.0
  }
}

pub struct KeyConstraintConfig<'a> {
  pub constraint_modifiers: Option<&'a SyntaxDispatchTable>,
  pub features: KeyConstraintFeatures,
}

impl<'a> KeyConstraintConfig<'a> {
  pub const fn all(constraint_modifiers: &'a SyntaxDispatchTable) -> Self {
    Self {
      constraint_modifiers: Some(constraint_modifiers),
      features: KeyConstraintFeatures::ALL,
    }
  }

  pub const fn index_all() -> Self {
    Self {
      constraint_modifiers: None,
      features: KeyConstraintFeatures::ALL,
    }
  }
}
