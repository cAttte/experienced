use twilight_interactions::command::{CommandModel, CreateCommand, ResolvedUser};

#[derive(CommandModel, CreateCommand)]
#[command(
    name = "leaderboard",
    desc = "See the leaderboard for this server",
    dm_permission = false
)]
pub struct LeaderboardCommand {
    #[command(desc = "User to check level of")]
    pub user: Option<ResolvedUser>,
    #[command(desc = "Page to jump to", min_value = 1)]
    pub page: Option<i64>,
}

#[derive(CommandModel, CreateCommand)]
#[command(
    name = "sealevel",
    desc = "Check ranks and levels",
    dm_permission = false
)]
pub enum SealevelCommand {
    #[command(name = "view")]
    View(SealevelViewCommand),
}

#[derive(CommandModel, CreateCommand)]
#[command(name = "view", desc = "Check someone's rank and level")]
pub struct SealevelViewCommand {
    #[command(desc = "User to check level of (defaults to you)")]
    pub user: Option<ResolvedUser>,
}
