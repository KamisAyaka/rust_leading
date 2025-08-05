// 导出所有指令模块的公共接口
pub use admin::*;
pub use borrow::*;
pub use deposit::*;
pub use liquidate::*;
pub use repay::*;
pub use withdraw::*;

// 声明各个指令模块
pub mod admin;
pub mod borrow;
pub mod deposit;
pub mod liquidate;
pub mod repay;
pub mod withdraw;