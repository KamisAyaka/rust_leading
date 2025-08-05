use anchor_lang::prelude::*;

/// 用户账户结构
/// 存储每个用户在协议中的存款和借款信息
#[account]
#[derive(InitSpace)]
pub struct User {
    /// 账户所有者公钥
    pub owner: Pubkey,
    
    /// 用户存入的 SOL 数量
    pub deposited_sol: u64,
    
    /// 用户 SOL 存款对应的份额（用于计算利息）
    pub deposited_sol_shares: u64,
    
    /// 用户借入的 SOL 数量
    pub borrowed_sol: u64,
    
    /// 用户 SOL 借款对应的份额（用于计算利息）
    pub borrowed_sol_shares: u64,
    
    /// 用户存入的 USDC 数量
    pub deposited_usdc: u64,
    
    /// 用户 USDC 存款对应的份额（用于计算利息）
    pub deposited_usdc_shares: u64,
    
    /// 用户借入的 USDC 数量
    pub borrowed_usdc: u64,
    
    /// 用户 USDC 借款对应的份额（用于计算利息）
    pub borrowed_usdc_shares: u64,
    
    /// 用户使用的 USDC 合约地址
    pub usdc_address: Pubkey,
    
    /// 上次存款更新时间戳（用于计算利息）
    pub last_update: i64,
    
    /// 上次借款更新时间戳（用于计算利息）
    pub last_update_borrowed: i64,
}

/// 银行账户结构
/// 存储整个协议的资金池信息和风险参数
#[account]
#[derive(InitSpace)]
pub struct Bank {
    /// 银行管理员公钥
    pub authority: Pubkey,
    
    /// 此银行支持的代币合约地址
    pub mint_address: Pubkey,
    
    /// 总存款数量（包括利息）
    pub total_deposits: u64,
    
    /// 总存款份额（用于计算用户存款收益）
    pub total_deposit_shares: u64,
    
    /// 总借款数量（包括利息）
    pub total_borrows: u64,
    
    /// 总借款份额（用于计算用户借款利息）
    pub total_borrow_shares: u64,
    
    /// 清算阈值（健康因子低于此值时可被清算）
    pub liquidation_threshold: u64,
    
    /// 清算奖励（清算人获得的额外奖励比例）
    pub liquidation_bonus: u64,
    
    /// 清算关闭因子（一次清算最多能偿还的债务比例）
    pub liquidation_close_factor: u64,
    
    /// 最大贷款价值比（用户最多能借入其抵押品价值的比例）
    pub max_ltv: u64,
    
    /// 上次更新时间戳（用于计算利息）
    pub last_update: i64,
    
    /// 年化利率（用于计算存款和借款的复利）
    pub interest_rate: u64,
}