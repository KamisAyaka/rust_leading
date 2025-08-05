use anchor_lang::prelude::*;
use anchor_spl::token_interface;

use crate::borrow::calculate_accrued_interest;
use crate::error::ErrorCode;
use crate::state::{Bank, User};
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{Mint, TokenAccount, TokenInterface, TransferChecked},
};

/// 提款操作的上下文结构
/// 定义了执行提款操作所需的所有账户信息
#[derive(Accounts)]
pub struct Withdraw<'info> {
    /// 签名者账户（提款用户）
    #[account(mut)]
    pub signer: Signer<'info>,
    
    /// 提取的代币合约
    pub mint: InterfaceAccount<'info, Mint>,
    
    /// 银行账户，用于更新总存款信息
    #[account(
        mut,
        seeds = [mint.key().as_ref()],
        bump,
    )]
    pub bank: Account<'info, Bank>,

    /// 银行的代币账户，将转出用户提取的资金
    #[account(
        mut,
        seeds = [b"treasury",mint.key().as_ref()],
        bump,
    )]
    pub bank_token_account: InterfaceAccount<'info, TokenAccount>,

    /// 用户账户，用于更新用户存款信息
    #[account(
        mut,
        seeds = [signer.key().as_ref()],
        bump,
    )]
    pub user_account: Account<'info, User>,

    /// 用户的代币账户，将接收提取的资金
    /// 如果账户不存在则创建
    #[account(
        init_if_needed,
        payer = signer,
        associated_token::mint = mint,
        associated_token::authority = signer,
        associated_token::token_program = token_program,
    )]
    pub user_token_account: InterfaceAccount<'info, TokenAccount>,
    
    /// SPL Token 程序接口
    pub token_program: Interface<'info, TokenInterface>,
    
    /// Solana 系统程序
    pub system_program: Program<'info, System>,
    
    /// SPL Associated Token 程序接口
    pub associated_token_program: Program<'info, AssociatedToken>,
}

/// 处理提款的核心逻辑
/// 将用户指定数量的代币从银行转移到用户账户，并更新相关账户信息
/// 
/// 参数:
/// - amount: 提取代币的数量
pub fn process_withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let user = &mut ctx.accounts.user_account;
    let deposit_share: u64;
    
    // 根据代币类型获取用户对应的存款份额
    if ctx.accounts.mint.to_account_info().key() == user.usdc_address {
        deposit_share = user.deposited_usdc_shares;
    } else {
        deposit_share = user.deposited_sol_shares;
    }

    // 更新银行总存款以反映累积的利息
    // 使用简单的利息公式: 新总额 = 原总额 * (1 + 利率 * 时间)
    let bank = &mut ctx.accounts.bank;
    bank.total_deposits =
        calculate_accrued_interest(bank.total_deposits, bank.interest_rate, bank.last_update)?;

    // 计算每份额的价值
    let value_per_share = bank.total_deposits as f64 / bank.total_deposit_shares as f64;

    // 计算用户的存款价值
    // 用户的存款价值 = 用户持有的份额数 * 每份额的价值
    let user_value = deposit_share as f64 * value_per_share;

    // 检查用户是否有足够的资金进行提取
    if amount as f64 > user_value {
        return Err(ErrorCode::InsufficientFunds.into());
    }

    // 创建代币转移的 CPI 上下文
    let transfer_cpi_accounts = TransferChecked {
        from: ctx.accounts.bank_token_account.to_account_info(),
        to: ctx.accounts.user_token_account.to_account_info(),
        authority: ctx.accounts.bank_token_account.to_account_info(),
        mint: ctx.accounts.mint.to_account_info(),
    };

    let cpi_program = ctx.accounts.token_program.to_account_info();

    let mint_key = ctx.accounts.mint.key();

    // 构造银行账户的签名种子
    let signer_seeds: &[&[&[u8]]] = &[&[
        b"treasury",
        mint_key.as_ref(),
        &[ctx.bumps.bank_token_account],
    ]];

    // 使用银行账户作为签名者创建 CPI 上下文
    let cpi_ctx = CpiContext::new_with_signer(cpi_program, transfer_cpi_accounts, signer_seeds);

    let decimals = ctx.accounts.mint.decimals;

    // 执行代币转移操作
    token_interface::transfer_checked(cpi_ctx, amount, decimals)?;

    // 更新银行和用户的存款记录
    let bank = &mut ctx.accounts.bank;

    // 基于每份额价值计算要移除的份额数量
    // 要移除的份额 = 提取金额 / 每份额价值
    let shares_to_remove = (amount as f64 / value_per_share) as u64;

    // 更新用户账户
    let user = &mut ctx.accounts.user_account;
    if ctx.accounts.mint.to_account_info().key() == user.usdc_address {
        user.deposited_usdc_shares -= shares_to_remove;
    } else {
        user.deposited_sol_shares -= shares_to_remove;
    }

    // 更新银行总存款和总份额
    bank.total_deposits -= amount;
    bank.total_deposit_shares -= shares_to_remove;

    // 更新银行的最后更新时间
    bank.last_update = Clock::get()?.unix_timestamp;
    Ok(())
}