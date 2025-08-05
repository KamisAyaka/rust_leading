use std::f32::consts::E;

use anchor_lang::prelude::*;
use anchor_spl::token_interface;
use pyth_solana_receiver_sdk::price_update::{get_feed_id_from_hex, PriceUpdateV2};

use crate::constants::{MAX_AGE, SOL_USD_FEED_ID, USDC_USD_FEED_ID};
use crate::error::ErrorCode;
use crate::state::{Bank, User};
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{Mint, TokenAccount, TokenInterface, TransferChecked},
};

/// 借款操作的上下文结构
/// 定义了执行借款操作所需的所有账户信息
#[derive(Accounts)]
pub struct Borrow<'info> {
    /// 签名者账户（借款用户）
    #[account(mut)]
    pub signer: Signer<'info>,

    /// 借入的代币合约
    pub mint: InterfaceAccount<'info, Mint>,

    /// 银行账户，用于更新总借款信息
    #[account(
        mut,
        seeds = [mint.key().as_ref()],
        bump,
    )]
    pub bank: Account<'info, Bank>,

    /// 银行的代币账户，将转出用户借入的资金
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

    /// 用户的代币账户，将接收借入的资金
    /// 如果账户不存在则创建
    #[account(
        init_if_needed,
        payer = signer,
        associated_token::mint = mint,
        associated_token::authority = signer,
        associated_token::token_program = token_program,
    )]
    pub user_token_account: InterfaceAccount<'info, TokenAccount>,

    /// 价格更新账户，用于获取资产的实时价格
    pub price_update: Account<'info, PriceUpdateV2>,

    /// SPL Token 程序接口
    pub token_program: Interface<'info, TokenInterface>,
    
    /// Solana 系统程序
    pub system_program: Program<'info, System>,
    
    /// SPL Associated Token 程序接口
    pub associated_token_program: Program<'info, AssociatedToken>,
}

/// 处理借款的核心逻辑
/// 允许用户借入指定数量的资产（需有足够抵押品），并更新相关账户信息
/// 
/// 参数:
/// - amount: 借入代币的数量
pub fn process_borrow(ctx: Context<Borrow>, amount: u64) -> Result<()> {
    let bank = &mut ctx.accounts.bank;
    let user = &mut ctx.accounts.user_account;

    let price_update = &ctx.accounts.price_update;

    // 计算用户的总抵押品价值
    let total_collateral: u64;

    match ctx.accounts.mint.to_account_info().key() {
        key if key == user.usdc_address => {
            // 如果借入的是 USDC，则抵押品是 SOL
            let sol_feed_id = get_feed_id_from_hex(SOL_USD_FEED_ID)?;
            let sol_price =
                price_update.get_price_no_older_than(&Clock::get()?, MAX_AGE, &sol_feed_id)?;
            // 计算抵押的 SOL 数量（考虑利息）
            let new_value = calculate_accrued_interest(
                user.deposited_sol,
                bank.interest_rate,
                user.last_update,
            )?;
            // 计算抵押品总价值 = SOL 价格 * SOL 数量
            total_collateral = sol_price.price as u64 * new_value;
        }
        _ => {
            // 如果借入的是 SOL，则抵押品是 USDC
            let usdc_feed_id = get_feed_id_from_hex(USDC_USD_FEED_ID)?;
            let usdc_price =
                price_update.get_price_no_older_than(&Clock::get()?, MAX_AGE, &usdc_feed_id)?;
            // 计算抵押的 USDC 数量（考虑利息）
            let new_value = calculate_accrued_interest(
                user.deposited_usdc,
                bank.interest_rate,
                user.last_update,
            )?;
            // 计算抵押品总价值 = USDC 价格 * USDC 数量
            total_collateral = usdc_price.price as u64 * new_value;
        }
    }

    // 计算用户可借金额 = 抵押品总价值 * 清算阈值
    let borrowable_amount = total_collateral
        .checked_mul(bank.liquidation_threshold)
        .unwrap();

    // 检查用户是否尝试借入超过其允许的最大金额
    if borrowable_amount < amount {
        return Err(ErrorCode::OverBorrowableAmount.into());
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
    let cpi_ctx = CpiContext::new_with_signer(cpi_program, transfer_cpi_accounts, &signer_seeds);

    let decimals = ctx.accounts.mint.decimals;

    // 执行代币转移操作
    token_interface::transfer_checked(cpi_ctx, amount, decimals)?;

    // 如果银行总借款为0，则初始化借款信息
    if bank.total_borrows == 0 {
        bank.total_borrows = amount;
        bank.total_borrow_shares = amount;
    }

    // 计算借款比例和用户份额
    let borrow_ratio = amount.checked_div(bank.total_borrows).unwrap();
    let user_shares = bank.total_borrow_shares.checked_mul(borrow_ratio).unwrap();

    // 根据代币类型更新用户借款信息
    match ctx.accounts.mint.to_account_info().key() {
        key if key == user.usdc_address => {
            user.borrowed_usdc += amount;
            user.borrowed_usdc_shares += user_shares;
        }
        _ => {
            user.borrowed_sol += amount;
            user.borrowed_sol_shares += user_shares;
        }
    }
    
    // 更新用户最后借款更新时间
    user.last_update_borrowed = Clock::get().unwrap().unix_timestamp;

    Ok(())
}

/// 计算应计利息的函数
/// 使用复利公式计算一段时间后的价值
/// 
/// 参数:
/// - deposit: 初始存款金额
/// - interest_rate: 年化利率
/// - last_updated: 上次更新时间戳
/// 
/// 返回:
/// - 考虑利息后的当前价值
pub fn calculate_accrued_interest(
    deposit: u64,
    interest_rate: u64,
    last_updated: i64,
) -> Result<u64> {
    let current_time = Clock::get()?.unix_timestamp;
    let time_diff = current_time - last_updated;
    // 使用复利公式: 新价值 = 原价值 * e^(利率 * 时间)
    let new_value =
        (deposit as f64 * E.powf(interest_rate as f32 * time_diff as f32) as f64) as u64;
    Ok(new_value)
}