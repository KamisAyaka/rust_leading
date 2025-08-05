use anchor_lang::prelude::*;

use anchor_spl::token_interface;

use crate::borrow::calculate_accrued_interest;
use crate::error::ErrorCode;
use crate::state::{Bank, User};
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{Mint, TokenAccount, TokenInterface, TransferChecked},
};

/// 还款操作的上下文结构
/// 定义了执行还款操作所需的所有账户信息
#[derive(Accounts)]
pub struct Repay<'info> {
    /// 签名者账户（还款用户）
    #[account(mut)]
    pub signer: Signer<'info>,
    
    /// 偿还的代币合约
    pub mint: InterfaceAccount<'info, Mint>,
    
    /// 银行账户，用于更新总借款信息
    #[account(
        mut,
        seeds = [mint.key().as_ref()],
        bump,
    )]
    pub bank: Account<'info, Bank>,

    /// 银行的代币账户，将接收用户偿还的资金
    #[account(
        mut,
        seeds = [b"treasury",mint.key().as_ref()],
        bump,
    )]
    pub bank_token_account: InterfaceAccount<'info, TokenAccount>,

    /// 用户账户，用于更新用户借款信息
    #[account(
        mut,
        seeds = [signer.key().as_ref()],
        bump,
    )]
    pub user_account: Account<'info, User>,

    /// 用户的代币账户，资金将从这里转移出去
    #[account(
        mut,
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

/// 处理还款的核心逻辑
/// 允许用户偿还指定数量的借款，并更新相关账户信息
/// 
/// 参数:
/// - amount: 偿还代币的数量
pub fn process_repay(ctx: Context<Repay>, amount: u64) -> Result<()> {
    let user = &mut ctx.accounts.user_account;

    // 获取用户当前借款金额
    let borrow_value: u64;

    match ctx.accounts.mint.to_account_info().key() {
        key if key == user.usdc_address => {
            borrow_value = user.borrowed_usdc;
        }
        _ => {
            borrow_value = user.borrowed_sol;
        }
    }

    let bank = &mut ctx.accounts.bank;
    
    // 更新银行总借款以反映累积的利息
    bank.total_borrows = calculate_accrued_interest(
        bank.total_borrows,
        bank.interest_rate,
        user.last_update_borrowed,
    )?;
    
    // 计算每份额的价值
    let value_per_share = bank.total_borrows as f64 / bank.total_borrow_shares as f64;

    // 计算用户的借款价值 = 用户借款份额 * 每份额的价值
    let user_value = borrow_value * value_per_share as u64;

    // 检查用户是否尝试偿还超过其实际欠款的金额
    if amount > user_value {
        return Err(ErrorCode::OverRepay.into());
    }

    // 创建代币转移的 CPI 上下文
    let transfer_cpi_accounts = TransferChecked {
        from: ctx.accounts.user_token_account.to_account_info(),
        to: ctx.accounts.bank_token_account.to_account_info(),
        authority: ctx.accounts.signer.to_account_info(),
        mint: ctx.accounts.mint.to_account_info(),
    };

    let cpi_program = ctx.accounts.token_program.to_account_info();

    let cpi_ctx = CpiContext::new(cpi_program, transfer_cpi_accounts);

    let decimals = ctx.accounts.mint.decimals;

    // 执行代币转移操作
    token_interface::transfer_checked(cpi_ctx, amount, decimals)?;

    // 计算还款比例和用户份额
    let borrow_ratio = amount.checked_div(bank.total_borrows).unwrap();
    let user_shares = bank.total_borrow_shares.checked_mul(borrow_ratio).unwrap();

    // 根据代币类型更新用户借款信息
    match ctx.accounts.mint.to_account_info().key() {
        key if key == user.usdc_address => {
            user.borrowed_usdc -= amount;
            user.borrowed_usdc_shares -= user_shares;
        }
        _ => {
            user.borrowed_sol -= amount;
            user.borrowed_sol_shares -= user_shares;
        }
    }

    // 更新银行总借款和总份额
    bank.total_borrows -= amount;
    bank.total_borrow_shares -= user_shares;

    Ok(())
}