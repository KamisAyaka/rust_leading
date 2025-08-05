use anchor_lang::prelude::*;

/// Solana 链上 SOL/USD 价格预言机 Feed ID
/// 用于获取 SOL 的实时美元价格
#[constant]
pub const SOL_USD_FEED_ID: &str =
    "0xef0d8b6fda2ceba41da15d4095d1da392a0d2f8ed0c6c7bc0f4cfac8c280b56d";
    
/// Solana 链上 USDC/USD 价格预言机 Feed ID
/// 用于获取 USDC 的实时美元价格
pub const USDC_USD_FEED_ID: &str =
    "0xeaa020c61cc479712813461ce153894a96a6c00b21ed0cfc2798d1f9a9e9c94a";
    
/// 价格数据最大有效时间（秒）
/// 超过此时间的价格数据将被视为过期
pub const MAX_AGE: u64 = 100;