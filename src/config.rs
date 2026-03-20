//! Configuration structures for HFT system

use serde::{Deserialize, Serialize};
use hft_shared_types::{StrategyId, SymbolId, ExchangeId, Price, Money, Timestamp};

/// System-wide configuration for HFT trading
#[derive(Debug, Clone)]
#[repr(C)]
pub struct SystemConfig {
    /// Global system settings
    pub global: GlobalConfig,
    
    /// Exchange configurations
    pub exchanges: Vec<ExchangeConfig>,
    
    /// Strategy configurations
    pub strategies: Vec<StrategyConfig>,
    
    /// Risk management settings
    pub risk: RiskConfig,
    
    /// Performance settings
    pub performance: PerformanceConfig,
    
    /// Cache line padding to prevent false sharing
    _pad: [u8; 64],
}

/// Global system configuration
#[derive(Debug, Clone)]
#[repr(C)]
pub struct GlobalConfig {
    /// System-wide maximum position size
    pub max_position_size: Money,
    
    /// Default timeout for operations (in nanoseconds)
    pub default_timeout: Timestamp,
    
    /// Maximum number of concurrent strategies
    pub max_concurrent_strategies: u32,
    
    /// System-wide risk limits
    pub global_risk_limit: Money,
    
    /// Cache line padding to prevent false sharing
    _pad: [u8; 64],
}

/// Exchange-specific configuration
#[derive(Debug, Clone)]
#[repr(C)]
pub struct ExchangeConfig {
    /// Exchange identifier
    pub exchange_id: ExchangeId,
    
    /// Exchange name
    pub name: String,
    
    /// API endpoint
    pub endpoint: String,
    
    /// Maximum order rate (orders per second)
    pub max_order_rate: u32,
    
    /// Minimum tick size
    pub min_tick_size: Price,
    
    /// Connection timeout (in nanoseconds)
    pub connection_timeout: Timestamp,
    
    /// Cache line padding to prevent false sharing
    _pad: [u8; 64],
}

/// Strategy-specific configuration
#[derive(Debug, Clone)]
#[repr(C)]
pub struct StrategyConfig {
    /// Strategy identifier
    pub strategy_id: StrategyId,
    
    /// Strategy name
    pub name: String,
    
    /// Enabled symbols for this strategy
    pub enabled_symbols: Vec<SymbolId>,
    
    /// Maximum position per symbol
    pub max_position_per_symbol: Money,
    
    /// Strategy-specific risk limit
    pub risk_limit: Money,
    
    /// Cache line padding to prevent false sharing
    _pad: [u8; 64],
}

/// Risk management configuration
#[derive(Debug, Clone)]
#[repr(C)]
pub struct RiskConfig {
    /// Maximum daily loss limit
    pub max_daily_loss: Money,
    
    /// Maximum position size across all strategies
    pub max_total_position: Money,
    
    /// VaR confidence level (0.0 to 1.0)
    pub var_confidence: f64,
    
    /// Stress test scenarios
    pub stress_scenarios: Vec<StressScenario>,
    
    /// Cache line padding to prevent false sharing
    _pad: [u8; 64],
}

/// Stress scenario for risk testing
#[derive(Debug, Clone)]
#[repr(C)]
pub struct StressScenario {
    /// Scenario name
    pub name: String,
    
    /// Market shock percentage (negative for downturns)
    pub market_shock: f64,
    
    /// Volume multiplier
    pub volume_multiplier: f64,
    
    /// Volatility multiplier
    pub volatility_multiplier: f64,
    
    /// Cache line padding to prevent false sharing
    _pad: [u8; 64],
}

/// Performance configuration
#[derive(Debug, Clone)]
#[repr(C)]
pub struct PerformanceConfig {
    /// Enable SIMD optimizations
    pub enable_simd: bool,
    
    /// Thread pool size for parallel processing
    pub thread_pool_size: usize,
    
    /// Cache size for hot data (in bytes)
    pub cache_size: usize,
    
    /// Enable LTO optimizations
    pub enable_lto: bool,
    
    /// Cache line padding to prevent false sharing
    _pad: [u8; 64],
}

impl Default for SystemConfig {
    #[inline(always)]
    fn default() -> Self {
        Self {
            global: GlobalConfig::default(),
            exchanges: Vec::with_capacity(8), // Pre-allocate for typical exchange count
            strategies: Vec::with_capacity(16), // Pre-allocate for typical strategy count
            risk: RiskConfig::default(),
            performance: PerformanceConfig::default(),
            _pad: [0; 64],
        }
    }
}

impl Default for GlobalConfig {
    #[inline(always)]
    fn default() -> Self {
        Self {
            max_position_size: Money::from_decimal(1_000_000.0), // $1,000,000
            default_timeout: Timestamp::from_nanos(5_000_000_000), // 5 seconds
            max_concurrent_strategies: 32,
            global_risk_limit: Money::from_decimal(10_000_000.0), // $10,000,000
            _pad: [0; 64],
        }
    }
}

impl Default for ExchangeConfig {
    #[inline(always)]
    fn default() -> Self {
        Self {
            exchange_id: ExchangeId(1),
            name: "Default Exchange".to_string(),
            endpoint: "ws://localhost:8080".to_string(),
            max_order_rate: 1000,
            min_tick_size: Price::from_decimal(0.01),
            connection_timeout: Timestamp::from_nanos(10_000_000_000), // 10 seconds
            _pad: [0; 64],
        }
    }
}

impl Default for StrategyConfig {
    #[inline(always)]
    fn default() -> Self {
        Self {
            strategy_id: StrategyId(1),
            name: "Default Strategy".to_string(),
            enabled_symbols: Vec::with_capacity(32), // Pre-allocate for typical symbol count
            max_position_per_symbol: Money::from_decimal(100_000.0), // $100,000
            risk_limit: Money::from_decimal(1_000_000.0), // $1,000,000
            _pad: [0; 64],
        }
    }
}

impl Default for RiskConfig {
    #[inline(always)]
    fn default() -> Self {
        Self {
            max_daily_loss: Money::from_decimal(-1_000_000.0), // -$1,000,000 (negative for loss)
            max_total_position: Money::from_decimal(5_000_000.0), // $5,000,000
            var_confidence: 0.95,
            stress_scenarios: Vec::with_capacity(8), // Pre-allocate for typical scenario count
            _pad: [0; 64],
        }
    }
}

impl Default for StressScenario {
    #[inline(always)]
    fn default() -> Self {
        Self {
            name: "Market Crash".to_string(),
            market_shock: -0.20, // -20%
            volume_multiplier: 2.0,
            volatility_multiplier: 3.0,
            _pad: [0; 64],
        }
    }
}

impl Default for PerformanceConfig {
    #[inline(always)]
    fn default() -> Self {
        Self {
            enable_simd: true,
            thread_pool_size: num_cpus::get(),
            cache_size: 1024 * 1024 * 64, // 64MB
            enable_lto: true,
            _pad: [0; 64],
        }
    }
}
