//! Provider interface for TaskStore instances.
//!
//! Simplified version without Neo4j kernel dependencies.

use crate::task::progress::TaskStore;
use std::sync::Arc;

/// Provider trait for TaskStore instances.
///
/// Implementations can provide different strategies for accessing TaskStores,
/// such as from a global registry, dependency injection, or configuration.
pub trait TaskStoreProvider: Send + Sync {
    /// Get TaskStore for a given database name.
    fn get_task_store(&self, database_name: &str) -> Arc<dyn TaskStore>;
}

/// Basic implementation using TaskStoreHolder.
///
/// This is simpler than Neo4j's procedure context integration.
/// It delegates to the global TaskStoreHolder registry.
///
/// # Examples
///
/// ```
/// use gds::core::utils::progress::*;
///
/// let provider = SimpleTaskStoreProvider;
/// let store = provider.get_task_store("neo4j");
///
/// let job_id = JobId::new();
/// let task = Task::new("Process".to_string(), 1000);
/// store.store("alice".to_string(), job_id, task);
/// ```
pub struct SimpleTaskStoreProvider;

impl TaskStoreProvider for SimpleTaskStoreProvider {
    fn get_task_store(&self, database_name: &str) -> Arc<dyn TaskStore> {
        #[allow(deprecated)]
        super::task_store_holder::TaskStoreHolder::get_task_store(database_name)
    }
}

/// Factory for creating TaskStore providers.
///
/// Provides convenient access to standard provider implementations.
pub struct TaskStoreProviders;

impl TaskStoreProviders {
    /// Get the default TaskStore provider.
    ///
    /// Returns a SimpleTaskStoreProvider that uses TaskStoreHolder.
    pub fn default_provider() -> Arc<dyn TaskStoreProvider> {
        Arc::new(SimpleTaskStoreProvider)
    }

    /// Create a provider for a specific database.
    ///
    /// Returns a closure that always returns the same database's store.
    pub fn for_database(database_name: String) -> impl Fn() -> Arc<dyn TaskStore> {
        move || {
            #[allow(deprecated)]
            super::task_store_holder::TaskStoreHolder::get_task_store(&database_name)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::task::progress::task_store_holder::{
        lock_task_store_holder_for_test, TaskStoreHolder,
    };
    use crate::task::progress::{JobId, Task};

    #[test]
    fn test_simple_provider_get_store() {
        let _guard = lock_task_store_holder_for_test();
        let db_name = "test_provider_simple_get";

        #[allow(deprecated)]
        TaskStoreHolder::purge(db_name);

        let provider = SimpleTaskStoreProvider;
        let store = provider.get_task_store(db_name);

        // Should be able to use the store
        let job_id = JobId::new();
        let task = Task::new("Test".to_string(), vec![]);
        store.store("alice".to_string(), job_id, task);

        assert_eq!(store.task_count(), 1);
    }

    #[test]
    fn test_simple_provider_returns_same_store() {
        let _guard = lock_task_store_holder_for_test();
        let db_name = "test_provider_same_store";

        #[allow(deprecated)]
        TaskStoreHolder::purge(db_name);

        let provider = SimpleTaskStoreProvider;
        let store1 = provider.get_task_store(db_name);
        let store2 = provider.get_task_store(db_name);

        // Should be the same store
        assert!(Arc::ptr_eq(&store1, &store2));
    }

    #[test]
    fn test_simple_provider_different_databases() {
        let _guard = lock_task_store_holder_for_test();
        let db1 = "test_provider_diff_stores_db1";
        let db2 = "test_provider_diff_stores_db2";

        #[allow(deprecated)]
        {
            TaskStoreHolder::purge(db1);
            TaskStoreHolder::purge(db2);
        }

        let provider = SimpleTaskStoreProvider;
        let store1 = provider.get_task_store(db1);
        let store2 = provider.get_task_store(db2);

        // Should be different stores
        assert!(!Arc::ptr_eq(&store1, &store2));
    }

    #[test]
    fn test_default_provider() {
        let _guard = lock_task_store_holder_for_test();
        let db_name = "test_provider_default";

        #[allow(deprecated)]
        TaskStoreHolder::purge(db_name);

        let provider = TaskStoreProviders::default_provider();
        let store = provider.get_task_store(db_name);

        assert_eq!(store.task_count(), 0);
    }

    #[test]
    fn test_for_database_factory() {
        let _guard = lock_task_store_holder_for_test();
        let db_name = "test_provider_for_db_unique";

        #[allow(deprecated)]
        TaskStoreHolder::purge(db_name);

        let get_store = TaskStoreProviders::for_database(db_name.to_string());

        // Call it multiple times
        let store1 = get_store();
        let store2 = get_store();

        // Should return the same store
        assert!(Arc::ptr_eq(&store1, &store2));
    }

    #[test]
    fn test_for_database_different_closures() {
        let _guard = lock_task_store_holder_for_test();
        let db1 = "test_provider_diff_db1";
        let db2 = "test_provider_diff_db2";

        #[allow(deprecated)]
        {
            TaskStoreHolder::purge(db1);
            TaskStoreHolder::purge(db2);
        }

        let get_store1 = TaskStoreProviders::for_database(db1.to_string());
        let get_store2 = TaskStoreProviders::for_database(db2.to_string());

        let store1 = get_store1();
        let store2 = get_store2();

        // Should return different stores
        assert!(!Arc::ptr_eq(&store1, &store2));
    }

    #[test]
    fn test_provider_trait_object() {
        let _guard = lock_task_store_holder_for_test();
        let db_name = "test_provider_trait_obj";

        #[allow(deprecated)]
        TaskStoreHolder::purge(db_name);

        // Test that we can use trait objects
        let provider: Arc<dyn TaskStoreProvider> = Arc::new(SimpleTaskStoreProvider);
        let store = provider.get_task_store(db_name);

        let job_id = JobId::new();
        let task = Task::new("Test".to_string(), vec![]);
        store.store("alice".to_string(), job_id, task);

        assert_eq!(store.task_count(), 1);
    }
}
