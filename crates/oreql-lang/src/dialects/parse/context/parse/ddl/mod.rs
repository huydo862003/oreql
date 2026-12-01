mod alter;
mod create;
mod drop;
mod truncate;

pub use create::{
  CreateTableConfig, CreateTablePostAliasConfig, CreateTablePostBodyConfig,
  CreateTablePostNameConfig, CreateTablePostSchemaConfig, CreateTablePostfixModifierConfig,
  CreateTablePrefixModifierConfig, CreateTableSchemaConfig,
};
