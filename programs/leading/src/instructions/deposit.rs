use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{self, Mint, TokenAccount, TokenInterface, TransferChecked},
};

use crate::borrow::calculate_accrued_interest;
use crate::state::{Bank, User};

/// 存款操作的上下文结构
/// 定义了执行存款操作所需的所有账户信息
#[derive(Accounts)]
pub struct Deposit<'info> {
    /// 签名者账户（存款用户）
    #[account(mut)]
    pub signer: Signer<'info>,

    /// 存入的代币合约
    pub mint: InterfaceAccount<'info, Mint>,

    /// 银行账户，用于更新总存款信息
    #[account(
        mut,
        seeds = [mint.key().as_ref()],
        bump,
    )]
    pub bank: Account<'info, Bank>,

    /// 银行的代币账户，将接收用户存入的资金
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

/// 处理存款的核心逻辑
/// 将用户指定数量的代币转移到银行，并更新相关账户信息
/// 
/// 参数:
/// - amount: 存入代币的数量
pub fn process_deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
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

    let bank = &mut ctx.accounts.bank;

    // 更新银行总存款以反映累积的利息
    bank.total_deposits =
        calculate_accrued_interest(bank.total_deposits, bank.interest_rate, bank.last_update)?;

    // 如果银行总存款为0，则初始化存款信息
    if bank.total_deposits == 0 {
        bank.total_deposits = amount;
        bank.total_deposit_shares = amount;
    }

    // 计算存款比例和用户份额
    let deposit_ratio = amount.checked_div(bank.total_deposits).unwrap();
    let user_shares = bank
        .total_deposit_shares
        .checked_mul(deposit_ratio)
        .unwrap();

    let user = &mut ctx.accounts.user_account;

    // 根据代币类型更新用户存款信息
    match ctx.accounts.mint.to_account_info().key() {
        key if key == user.usdc_address => {
            user.deposited_usdc_shares += user_shares;
        }
        _ => {
            user.deposited_sol_shares += user_shares;
        }
    }
    
    // 更新银行总存款和总份额
    bank.total_deposits += amount;
    bank.total_deposit_shares += user_shares;

    // 更新银行的最后更新时间
    bank.last_update = Clock::get()?.unix_timestamp;

    Ok(())
}