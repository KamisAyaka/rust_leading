#![allow(unexpected_cfgs)]
#![allow(deprecated)]
use anchor_lang::prelude::*;
use instructions::*;

mod constants;
mod error;
mod instructions;
mod state;

declare_id!("AuJoxvbUbvrvrHkKMz1RFHizK2E92GPorU3yzCRkHWUN");

/// Leading DeFi 协议主程序模块
/// 实现了一个完整的去中心化借贷协议，支持存款、借款、还款、提取和清算功能
#[program]
pub mod leading {
    use super::*;

    /// 初始化银行账户指令
    /// 创建一个新的银行账户，设置清算阈值和最大贷款价值比
    /// 
    /// 参数:
    /// - liquidation_threshold: 清算阈值（健康因子低于此值时可被清算）
    /// - max_ltv: 最大贷款价值比（用户最多能借入其抵押品价值的比例）
    pub fn init_bank(
        ctx: Context<InitBank>,
        liquidation_threshold: u64,
        max_ltv: u64,
    ) -> Result<()> {
        instructions::process_init_bank(ctx, liquidation_threshold, max_ltv)
    }
    
    /// 初始化用户账户指令
    /// 为新用户创建账户，并设置其使用的 USDC 合约地址
    /// 
    /// 参数:
    /// - usdc_address: 用户将使用的 USDC 代币合约地址
    pub fn init_user(ctx: Context<InitUser>, usdc_address: Pubkey) -> Result<()> {
        instructions::process_init_user(ctx, usdc_address)
    }
    
    /// 存款指令
    /// 允许用户向协议中存入指定数量的资产
    /// 
    /// 参数:
    /// - amount: 存入资产的数量
    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        instructions::process_deposit(ctx, amount)
    }
    
    /// 提款指令
    /// 允许用户从协议中提取指定数量的已存入资产
    /// 
    /// 参数:
    /// - amount: 提取资产的数量
    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        instructions::process_withdraw(ctx, amount)
    }

    /// 借款指令
    /// 允许用户借入指定数量的资产（需有足够抵押品）
    /// 
    /// 参数:
    /// - amount: 借入资产的数量
    pub fn borrow(ctx: Context<Borrow>, amount: u64) -> Result<()> {
        instructions::process_borrow(ctx, amount)
    }

    /// 还款指令
    /// 允许用户偿还指定数量的借款
    /// 
    /// 参数:
    /// - amount: 偿还资产的数量
    pub fn repay(ctx: Context<Repay>, amount: u64) -> Result<()> {
        instructions::process_repay(ctx, amount)
    }

    /// 清算指令
    /// 允许用户清算健康因子过低的借款人
    pub fn liquidate(ctx: Context<Liquidate>) -> Result<()> {
        instructions::process_liquidate(ctx)
    }
}