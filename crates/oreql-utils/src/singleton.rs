use std::any::{Any, TypeId};
use std::cell::RefCell;
use std::sync::{LazyLock, RwLock};

use rustc_hash::FxHashMap;

static GLOBAL_SINGLETONS: LazyLock<RwLock<FxHashMap<TypeId, &'static (dyn Any + Send + Sync)>>> =
  LazyLock::new(Default::default);

thread_local! {
  static LOCAL_SINGLETONS: RefCell<FxHashMap<TypeId, &'static (dyn Any + Send + Sync)>> =
    RefCell::new(FxHashMap::default());
}

/// Return a `&'static T` singleton initialized once per process via `T::default()`
///
/// Uses a thread-local `FxHashMap` in front of a global `RwLock<FxHashMap>` so that after the first access per type on a thread, lookups are lock-free O(1) and never recompute `T::default()`
#[inline]
pub fn singleton<T: Default + Send + Sync + 'static>() -> &'static T {
  let id = TypeId::of::<T>();
  if let Some(value) = LOCAL_SINGLETONS.with(|cache| cache.borrow().get(&id).copied()) {
    return value.downcast_ref().unwrap();
  }

  let value = {
    let read = GLOBAL_SINGLETONS.read().unwrap();
    read.get(&id).copied()
  }
  .unwrap_or_else(|| {
    let mut write = GLOBAL_SINGLETONS.write().unwrap();
    *write
      .entry(id)
      .or_insert_with(|| Box::leak(Box::new(T::default())))
  });

  LOCAL_SINGLETONS.with(|cache| cache.borrow_mut().insert(id, value));
  value.downcast_ref().unwrap()
}
