//! # Config Manager
//!
//! Configuration management for HFT system with shared types and performance optimizations.
//!
//! ## Features
//!
//! - **Shared Types Integration** - Uses hft-shared-types for consistency
//! - **Cache-Aligned Structures** - Optimized for HFT performance
//! - **Performance Optimizations** - SIMD-ready with LTO optimizations
//! - **Type Safety** - Strong typing with shared newtypes

pub mod config;
pub mod manager;

/// Prelude for convenient imports
pub mod prelude {
    pub use crate::config::SystemConfig;
    pub use crate::manager::ConfigManager;
}
