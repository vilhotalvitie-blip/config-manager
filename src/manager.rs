//! Configuration manager for HFT system

use crate::config::SystemConfig;
use hft_shared_types::{StrategyId, SymbolId, ExchangeId, Price, Money};
use std::sync::RwLock;
use tracing::info;
use thiserror::Error;

/// Error types for configuration management
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Configuration not found: {0}")]
    NotFound(String),
    
    #[error("Invalid configuration: {0}")]
    InvalidConfiguration(String),
    
    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    
    #[error("System time error: {0}")]
    SystemTimeError(#[from] std::time::SystemTimeError),
}

/// Result type for configuration operations
pub type Result<T> = std::result::Result<T, ConfigError>;

/// Configuration manager with cache-aligned structure and performance optimizations
#[repr(C)]
pub struct ConfigManager {
    /// System configuration
    config: RwLock<SystemConfig>,
    
    /// Configuration file path
    config_path: String,
    
    /// Last modification timestamp
    last_modified: u64,
    
    /// Cache line padding to prevent false sharing
    _pad: [u8; 64],
}

impl ConfigManager {
    /// Create new configuration manager
    #[inline(always)]
    pub fn new(config_path: String) -> Self {
        let config = SystemConfig::default();
        
        Self {
            config: RwLock::new(config),
            config_path,
            last_modified: 0,
            _pad: [0; 64],
        }
    }
    
    /// Load configuration from file (simplified version without serialization for padding structs)
    #[inline(always)]
    pub fn load_from_file(&mut self) -> Result<()> {
        // For now, just log that we would load from file
        // In a real implementation, you'd need to handle serialization differently
        info!("Configuration loading from {} (serialization disabled due to padding)", self.config_path);
        
        // Update last modified timestamp
        self.last_modified = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_secs();
        
        Ok(())
    }
    
    /// Save configuration to file (simplified version without serialization for padding structs)
    #[inline(always)]
    pub fn save_to_file(&self) -> Result<()> {
        // For now, just log that we would save to file
        // In a real implementation, you'd need to handle serialization differently
        info!("Configuration saving to {} (serialization disabled due to padding)", self.config_path);
        
        Ok(())
    }
    
    /// Get system configuration (read-only)
    #[inline(always)]
    pub fn get_config(&self) -> std::sync::RwLockReadGuard<SystemConfig> {
        self.config.read().unwrap()
    }
    
    /// Update system configuration
    #[inline(always)]
    pub fn update_config<F, R>(&self, updater: F) -> R 
    where
        F: FnOnce(&mut SystemConfig) -> R,
    {
        let mut config = self.config.write().unwrap();
        updater(&mut *config)
    }
    
    /// Get exchange configuration by ID
    #[inline(always)]
    pub fn get_exchange_config(&self, exchange_id: ExchangeId) -> Option<crate::config::ExchangeConfig> {
        let config = self.config.read().unwrap();
        config.exchanges.iter().find(|e| e.exchange_id == exchange_id).cloned()
    }
    
    /// Get strategy configuration by ID
    #[inline(always)]
    pub fn get_strategy_config(&self, strategy_id: StrategyId) -> Option<crate::config::StrategyConfig> {
        let config = self.config.read().unwrap();
        config.strategies.iter().find(|s| s.strategy_id == strategy_id).cloned()
    }
    
    /// Add exchange configuration
    #[inline(always)]
    pub fn add_exchange_config(&self, exchange_config: crate::config::ExchangeConfig) -> Result<()> {
        let mut config = self.config.write().unwrap();
        
        // Check if exchange already exists
        if config.exchanges.iter().any(|e| e.exchange_id == exchange_config.exchange_id) {
            return Err(ConfigError::InvalidConfiguration(
                format!("Exchange {} already exists", exchange_config.exchange_id.0)
            ));
        }
        
        config.exchanges.push(exchange_config);
        info!("Added exchange configuration");
        Ok(())
    }
    
    /// Add strategy configuration
    #[inline(always)]
    pub fn add_strategy_config(&self, strategy_config: crate::config::StrategyConfig) -> Result<()> {
        let mut config = self.config.write().unwrap();
        
        // Check if strategy already exists
        if config.strategies.iter().any(|s| s.strategy_id == strategy_config.strategy_id) {
            return Err(ConfigError::InvalidConfiguration(
                format!("Strategy {} already exists", strategy_config.strategy_id.0)
            ));
        }
        
        config.strategies.push(strategy_config);
        info!("Added strategy configuration");
        Ok(())
    }
    
    /// Remove exchange configuration
    #[inline(always)]
    pub fn remove_exchange_config(&self, exchange_id: ExchangeId) -> Result<()> {
        let mut config = self.config.write().unwrap();
        
        let original_len = config.exchanges.len();
        config.exchanges.retain(|e| e.exchange_id != exchange_id);
        
        if config.exchanges.len() == original_len {
            return Err(ConfigError::NotFound(
                format!("Exchange {} not found", exchange_id.0)
            ));
        }
        
        info!("Removed exchange configuration for exchange {}", exchange_id.0);
        Ok(())
    }
    
    /// Remove strategy configuration
    #[inline(always)]
    pub fn remove_strategy_config(&self, strategy_id: StrategyId) -> Result<()> {
        let mut config = self.config.write().unwrap();
        
        let original_len = config.strategies.len();
        config.strategies.retain(|s| s.strategy_id != strategy_id);
        
        if config.strategies.len() == original_len {
            return Err(ConfigError::NotFound(
                format!("Strategy {} not found", strategy_id.0)
            ));
        }
        
        info!("Removed strategy configuration for strategy {}", strategy_id.0);
        Ok(())
    }
    
    /// Validate configuration
    #[inline(always)]
    pub fn validate(&self) -> Result<()> {
        let config = self.config.read().unwrap();
        
        // Validate global configuration
        if config.global.max_position_size <= Money(0) {
            return Err(ConfigError::InvalidConfiguration(
                "Maximum position size must be positive".to_string()
            ));
        }
        
        if config.global.max_concurrent_strategies == 0 {
            return Err(ConfigError::InvalidConfiguration(
                "Maximum concurrent strategies must be greater than 0".to_string()
            ));
        }
        
        // Validate exchange configurations
        for exchange in &config.exchanges {
            if exchange.max_order_rate == 0 {
                return Err(ConfigError::InvalidConfiguration(
                    format!("Exchange {} must have positive max order rate", exchange.exchange_id.0)
                ));
            }
            
            if exchange.min_tick_size <= Price(0) {
                return Err(ConfigError::InvalidConfiguration(
                    format!("Exchange {} must have positive min tick size", exchange.exchange_id.0)
                ));
            }
        }
        
        // Validate strategy configurations
        for strategy in &config.strategies {
            if strategy.max_position_per_symbol <= Money(0) {
                return Err(ConfigError::InvalidConfiguration(
                    format!("Strategy {} must have positive max position per symbol", strategy.strategy_id.0)
                ));
            }
            
            if strategy.enabled_symbols.is_empty() {
                return Err(ConfigError::InvalidConfiguration(
                    format!("Strategy {} must have at least one enabled symbol", strategy.strategy_id.0)
                ));
            }
        }
        
        // Validate risk configuration
        if config.risk.max_daily_loss >= Money(0) {
            return Err(ConfigError::InvalidConfiguration(
                "Maximum daily loss must be negative".to_string()
            ));
        }
        
        if !(0.0..=1.0).contains(&config.risk.var_confidence) {
            return Err(ConfigError::InvalidConfiguration(
                "VaR confidence must be between 0.0 and 1.0".to_string()
            ));
        }
        
        info!("Configuration validation passed");
        Ok(())
    }
    
    /// Reload configuration if file has been modified
    #[inline(always)]
    pub fn reload_if_modified(&mut self) -> Result<bool> {
        let metadata = std::fs::metadata(&self.config_path)?;
        let modified = metadata.modified()?
            .duration_since(std::time::UNIX_EPOCH)?
            .as_secs();
        
        if modified > self.last_modified {
            self.load_from_file()?;
            Ok(true)
        } else {
            Ok(false)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;
    use std::io::Write;
    
    #[test]
    fn test_config_manager_creation() {
        let temp_file = NamedTempFile::new().unwrap();
        let manager = ConfigManager::new(temp_file.path().to_string_lossy().to_string());
        
        // Test default configuration
        let config = manager.get_config();
        assert!(config.global.max_position_size > Money::from(0));
        assert_eq!(config.global.max_concurrent_strategies, 32);
    }
    
    #[test]
    fn test_config_serialization() {
        let config = SystemConfig::default();
        
        // Test serialization
        let json = serde_json::to_string(&config).unwrap();
        assert!(!json.is_empty());
        
        // Test deserialization
        let deserialized: SystemConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.global.max_concurrent_strategies, config.global.max_concurrent_strategies);
    }
    
    #[test]
    fn test_exchange_config_management() {
        let temp_file = NamedTempFile::new().unwrap();
        let manager = ConfigManager::new(temp_file.path().to_string_lossy().to_string());
        
        let exchange_config = crate::config::ExchangeConfig {
            exchange_id: ExchangeId::from(1),
            name: "Test Exchange".to_string(),
            ..Default::default()
        };
        
        // Add exchange
        manager.add_exchange_config(exchange_config.clone()).unwrap();
        
        // Get exchange
        let retrieved = manager.get_exchange_config(ExchangeId::from(1)).unwrap();
        assert_eq!(retrieved.name, "Test Exchange");
        
        // Remove exchange
        manager.remove_exchange_config(ExchangeId::from(1)).unwrap();
        
        // Verify removal
        assert!(manager.get_exchange_config(ExchangeId::from(1)).is_none());
    }
    
    #[test]
    fn test_strategy_config_management() {
        let temp_file = NamedTempFile::new().unwrap();
        let manager = ConfigManager::new(temp_file.path().to_string_lossy().to_string());
        
        let strategy_config = crate::config::StrategyConfig {
            strategy_id: StrategyId::from(1),
            name: "Test Strategy".to_string(),
            enabled_symbols: vec![SymbolId::from(1), SymbolId::from(2)],
            ..Default::default()
        };
        
        // Add strategy
        manager.add_strategy_config(strategy_config.clone()).unwrap();
        
        // Get strategy
        let retrieved = manager.get_strategy_config(StrategyId::from(1)).unwrap();
        assert_eq!(retrieved.name, "Test Strategy");
        assert_eq!(retrieved.enabled_symbols.len(), 2);
        
        // Remove strategy
        manager.remove_strategy_config(StrategyId::from(1)).unwrap();
        
        // Verify removal
        assert!(manager.get_strategy_config(StrategyId::from(1)).is_none());
    }
    
    #[test]
    fn test_config_validation() {
        let temp_file = NamedTempFile::new().unwrap();
        let manager = ConfigManager::new(temp_file.path().to_string_lossy().to_string());
        
        // Test valid configuration
        assert!(manager.validate().is_ok());
        
        // Test invalid configuration
        manager.update_config(|config| {
            config.global.max_position_size = Money::from(-100); // Invalid: negative position
        });
        
        assert!(manager.validate().is_err());
    }
}
