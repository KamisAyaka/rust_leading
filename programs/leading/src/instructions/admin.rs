use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint,TokenAccount,TokenInterface};

use crate::state::{Bank,User};

/// 初始化银行账户的上下文结构
/// 定义了创建银行账户所需的所有账户信息
#[derive(Accounts)]
pub struct InitBank<'info> {
    /// 签名者账户（通常是管理员），需要支付创建账户的费用
    #[account(mut)]
    pub signer: Signer<'info>,
    
    /// 银行将支持的代币合约
    pub mint: InterfaceAccount<'info, Mint>,

    /// 银行账户，将被初始化并存储银行相关信息
    #[account(
        init, 
        payer = signer, 
        space = 8+ Bank::INIT_SPACE,
        seeds = [mint.key().as_ref()],
        bump,
    )]
    pub bank: Account<'info, Bank>,

    /// 银行的代币账户，用于存储用户存入的资金
    #[account(
        init,
        token::mint= mint,
        token::authority= bank_token_account,
        payer= signer,
        seeds = [b"treasury",mint.key().as_ref()],
        bump,
    )]
    pub bank_token_account: InterfaceAccount<'info, TokenAccount>,
    
    /// SPL Token 程序接口
    pub token_program: Interface<'info, TokenInterface>,
    
    /// Solana 系统程序，用于创建新账户
    pub system_program: Program<'info, System>,
}

/// 初始化用户账户的上下文结构
/// 定义了创建用户账户所需的所有账户信息
#[derive(Accounts)]
pub struct InitUser<'info> {
    /// 签名者账户（用户），需要支付创建账户的费用
    #[account(mut)]
    pub signer: Signer<'info>,
    
    /// 用户账户，将被初始化并存储用户相关信息
    #[account(
        init,
        payer = signer,
        space = 8+ User::INIT_SPACE,
        seeds = [signer.key().as_ref()],
        bump,
    )]
    pub user_account: Account<'info, User>,
    
    /// Solana 系统程序，用于创建新账户
    pub system_program: Program<'info, System>, 
}

/// 处理银行初始化的核心逻辑
/// 设置银行的基本参数，包括清算阈值和最大贷款价值比
/// 
/// 参数:
/// - liquidation_threshold: 清算阈值（健康因子低于此值时可被清算）
/// - max_ltv: 最大贷款价值比（用户最多能借入其抵押品价值的比例）
pub fn process_init_bank(ctx: Context<InitBank>,liquidation_threshold :u64,max_ltv :u64) -> Result<()> {
    let bank = &mut ctx.accounts.bank;
    bank.authority = ctx.accounts.signer.key();
    bank.mint_address = ctx.accounts.mint.key();
    bank.liquidation_threshold = liquidation_threshold;
    bank.max_ltv = max_ltv;
    bank.interest_rate = 0.05 as u64;
    Ok(())
}

/// 处理用户初始化的核心逻辑
/// 设置用户账户的所有者和使用的 USDC 合约地址
/// 
/// 参数:
/// - usdc_address: 用户将使用的 USDC 代币合约地址
pub fn process_init_user(ctx: Context<InitUser>,usdc_address:Pubkey) -> Result<()> {
    let user = &mut ctx.accounts.user_account;
    user.owner = ctx.accounts.signer.key();
    user.usdc_address = usdc_address;
    Ok(())
}