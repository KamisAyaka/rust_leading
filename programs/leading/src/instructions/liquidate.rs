use anchor_lang::prelude::*;
use anchor_spl::token_interface;
use pyth_solana_receiver_sdk::price_update::{get_feed_id_from_hex, PriceUpdateV2};

use crate::constants::{MAX_AGE, SOL_USD_FEED_ID, USDC_USD_FEED_ID};
use crate::error::ErrorCode;
use crate::instructions::calculate_accrued_interest;
use crate::state::{Bank, User};
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{Mint, TokenAccount, TokenInterface, TransferChecked},
};

/// 清算操作的上下文结构
/// 定义了执行清算操作所需的所有账户信息
#[derive(Accounts)]
pub struct Liquidate<'info> {
    /// 清算人账户（执行清算的用户）
    #[account(mut)]
    pub liquidator: Signer<'info>,

    /// 价格更新账户，用于获取资产的实时价格
    pub price_update: Account<'info, PriceUpdateV2>,
    
    /// 抵押品代币合约
    pub collateral_mint: InterfaceAccount<'info, Mint>,
    
    /// 借款代币合约
    pub borrow_mint: InterfaceAccount<'info, Mint>,

    /// 抵押品银行账户
    #[account(
        mut,
        seeds = [collateral_mint.key().as_ref()],
        bump,
    )]
    pub collateral_bank: Account<'info, Bank>,

    /// 借款银行账户
    #[account(
        mut,
        seeds = [borrow_mint.key().as_ref()],
        bump,
    )]
    pub borrow_bank: Account<'info, Bank>,

    /// 抵押品银行的代币账户
    #[account(
        mut,
        seeds = [b"treasury",collateral_mint.key().as_ref()],
        bump,
    )]
    pub collateral_bank_token_account: InterfaceAccount<'info, TokenAccount>,

    /// 借款银行的代币账户
    #[account(
        mut,
        seeds = [b"treasury",borrow_mint.key().as_ref()],
        bump,
    )]
    pub borrow_bank_token_account: InterfaceAccount<'info, TokenAccount>,

    /// 被清算用户的账户
    #[account(
        mut,
        seeds = [liquidator.key().as_ref()],
        bump,
    )]
    pub user_account: Account<'info, User>,

    /// 清算人的借款代币账户
    #[account(
        init_if_needed,
        payer = liquidator,
        associated_token::mint = borrow_mint,
        associated_token::authority = liquidator,
        associated_token::token_program = token_program,
    )]
    pub liquidator_borrowed_token_account: InterfaceAccount<'info, TokenAccount>,

    /// 清算人的抵押品代币账户
    #[account(
        init_if_needed,
        payer = liquidator,
        associated_token::mint = collateral_mint,
        associated_token::authority = liquidator,
        associated_token::token_program = token_program,
    )]
    pub liquidator_collateral_token_account: InterfaceAccount<'info, TokenAccount>,

    /// SPL Token 程序接口
    pub token_program: Interface<'info, TokenInterface>,
    
    /// Solana 系统程序
    pub system_program: Program<'info, System>,
    
    /// SPL Associated Token 程序接口
    pub associated_token_program: Program<'info, AssociatedToken>,
}

/// 处理清算的核心逻辑
/// 允许清算人清算健康因子过低的借款人，并获得清算奖励
pub fn process_liquidate(ctx: Context<Liquidate>) -> Result<()> {
    let collateral_bank = &mut ctx.accounts.collateral_bank;
    let borrow_bank = &mut ctx.accounts.borrow_bank;
    let user = &mut ctx.accounts.user_account;

    let price_update = &mut ctx.accounts.price_update;

    // 获取 SOL 和 USDC 的价格信息
    let sol_feed_id = get_feed_id_from_hex(SOL_USD_FEED_ID)?;
    let usdc_feed_id = get_feed_id_from_hex(USDC_USD_FEED_ID)?;

    let sol_price = price_update.get_price_no_older_than(&Clock::get()?, MAX_AGE, &sol_feed_id)?;
    let usdc_price =
        price_update.get_price_no_older_than(&Clock::get()?, MAX_AGE, &usdc_feed_id)?;

    // 计算用户的总抵押品价值和总借款价值
    let total_collateral: u64;
    let total_borrowed: u64;

    match ctx.accounts.collateral_mint.to_account_info().key() {
        key if key == user.usdc_address => {
            // 如果抵押品是 USDC，借款是 SOL
            let new_usdc = calculate_accrued_interest(
                user.deposited_usdc,
                collateral_bank.interest_rate,
                user.last_update,
            )?;
            // 计算抵押品总价值 = USDC 价格 * USDC 数量
            total_collateral = usdc_price.price as u64 * new_usdc;
            
            let new_sol = calculate_accrued_interest(
                user.borrowed_sol,
                borrow_bank.interest_rate,
                user.last_update_borrowed,
            )?;
            // 计算借款总价值 = SOL 价格 * SOL 数量
            total_borrowed = sol_price.price as u64 * new_sol;
        }
        _ => {
            // 如果抵押品是 SOL，借款是 USDC
            let new_sol = calculate_accrued_interest(
                user.deposited_sol,
                collateral_bank.interest_rate,
                user.last_update,
            )?;
            // 计算抵押品总价值 = SOL 价格 * SOL 数量
            total_collateral = new_sol * sol_price.price as u64;
            
            let new_usdc = calculate_accrued_interest(
                user.borrowed_usdc,
                borrow_bank.interest_rate,
                user.last_update_borrowed,
            )?;
            // 计算借款总价值 = USDC 价格 * USDC 数量
            total_borrowed = new_usdc * usdc_price.price as u64;
        }
    }

    // 计算健康因子 = (抵押品价值 * 清算阈值) / 借款价值
    let health_factor = ((total_collateral as f64 * collateral_bank.liquidation_threshold as f64)
        / total_borrowed as f64) as f64;

    // 如果健康因子过高，则不能进行清算
    if health_factor >= 1.0 {
        return Err(ErrorCode::HealthFactorTooHigh.into());
    }

    // 创建从清算人转移到借款银行的代币转移 CPI 上下文
    let transfer_to_bank = TransferChecked {
        from: ctx
            .accounts
            .liquidator_borrowed_token_account
            .to_account_info(),
        to: ctx.accounts.borrow_bank_token_account.to_account_info(),
        authority: ctx.accounts.liquidator.to_account_info(),
        mint: ctx.accounts.borrow_mint.to_account_info(),
    };

    let cpi_program = ctx.accounts.token_program.to_account_info();

    let cpi_ctx = CpiContext::new(cpi_program.clone(), transfer_to_bank);
    let decimals = ctx.accounts.borrow_mint.decimals;

    // 计算清算金额 = 总借款 * 清算关闭因子
    let liquidation_amount = total_borrowed
        .checked_mul(borrow_bank.liquidation_close_factor)
        .unwrap();
        
    // 执行代币转移操作（清算人偿还借款）
    token_interface::transfer_checked(cpi_ctx, liquidation_amount, decimals)?;

    // 计算清算人应得的抵押品数量 = 清算金额 * (1 + 清算奖励)
    let liquidator_amount =
        (liquidation_amount * collateral_bank.liquidation_bonus) + liquidation_amount;

    // 创建从抵押品银行转移到清算人的代币转移 CPI 上下文
    let transfer_to_liquidator = TransferChecked {
        from: ctx.accounts.collateral_bank_token_account.to_account_info(),
        to: ctx
            .accounts
            .liquidator_collateral_token_account
            .to_account_info(),
        authority: ctx.accounts.collateral_bank_token_account.to_account_info(),
        mint: ctx.accounts.collateral_mint.to_account_info(),
    };

    let mint_key = ctx.accounts.collateral_mint.key();

    // 构造抵押品银行账户的签名种子
    let signer_seeds: &[&[&[u8]]] = &[&[
        b"treasury",
        mint_key.as_ref(),
        &[ctx.bumps.collateral_bank_token_account],
    ]];

    // 使用抵押品银行账户作为签名者创建 CPI 上下文
    let cpi_ctx_to_liquidator =
        CpiContext::new_with_signer(cpi_program.clone(), transfer_to_liquidator, signer_seeds);
    let collateral_decimals = ctx.accounts.collateral_mint.decimals;

    // 执行代币转移操作（清算人获得抵押品奖励）
    token_interface::transfer_checked(
        cpi_ctx_to_liquidator,
        liquidator_amount,
        collateral_decimals,
    )?;

    Ok(())
}