//! 统一快照：各工具的输入转换之后的样子。只有数据结构，没有逻辑。
//!
//! 每一项都可能为空：工具没给、还没产生、或者格式不对。为空的项，对应的显示块就不显示。
//! 文字在转换时已经清洗过，渲染时可以直接打印。

use std::path::PathBuf;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Snapshot {
    /// 模型显示名，如 `Opus`
    pub model: Option<String>,
    /// 推理强度，如 `high`
    pub effort: Option<String>,
    /// 项目名：项目目录的最后一级
    pub project: Option<String>,
    /// 在哪个目录里查 git。只交给 git 命令当参数，不打印，所以没有清洗
    pub work_dir: Option<PathBuf>,
    /// git 分支和改动，由 git.rs 补进来
    pub git: Option<GitInfo>,
    /// 会话用时，毫秒
    pub elapsed_ms: Option<u64>,
    /// 工具按标价估算的会话费用，美元
    pub cost_usd: Option<f64>,
    /// 上下文已用比例，0–100
    pub context_pct: Option<f64>,
    /// 额度窗口，没有额度数据时为空列表
    pub quotas: Vec<Quota>,
    /// 状态栏可用的宽度（列），已扣掉工具要求留出的余量；不知道时为空
    pub width: Option<usize>,
}

/// 一个额度窗口：两个工具的额度统一成「名称 + 已用比例 + 重置时刻」。
#[derive(Debug, Clone, PartialEq)]
pub struct Quota {
    pub window: QuotaWindow,
    /// 已用比例，0–100
    pub used_pct: f64,
    /// 重置时刻，秒级时间戳
    pub resets_at: Option<i64>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum QuotaWindow {
    FiveHour,
    SevenDay,
    Weekly,
    /// 不认识的额度分组，照原名（已清洗）显示
    Other(String),
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct GitInfo {
    /// 分支名；没在分支上时是提交号前 7 位
    pub branch: String,
    /// 有没有未提交的改动（包括还没 git add 的新文件）
    pub dirty: bool,
    /// 工作区相对上次提交增加的行数
    pub added: u64,
    /// 工作区相对上次提交删除的行数
    pub removed: u64,
}
