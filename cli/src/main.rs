mod commands;
#[cfg(feature = "project")]
use commands::activity::ActivityArgs;
#[cfg(feature = "document")]
use commands::document::DocumentArgs;
#[cfg(feature = "project")]
use commands::project::ProjectArgs;
#[cfg(feature = "rate-limit")]
use commands::rate_limit::{RateLimitCommand, handle_rate_limit_command};
#[cfg(all(feature = "star", feature = "star_writable"))]
use commands::star::{StarArgs, handle_star_command};
#[cfg(feature = "team")]
use commands::team::{TeamArgs, handle_team_command};
#[cfg(feature = "user")]
use commands::user::UserArgs;
#[cfg(feature = "watching")]
use commands::watching::{WatchingCommand, handle_watching_command};
#[cfg(feature = "wiki")]
use commands::wiki::WikiArgs;

use backlog_api_client::client::BacklogApiClient;
use clap::Parser;
use std::env;

#[derive(Parser)]
#[clap(author, version, about, long_about = None)]
struct Cli {
    #[clap(subcommand)]
    command: Commands,
}

#[derive(Parser)]
enum Commands {
    /// Manage repositories
    #[cfg(feature = "git")]
    Repo(commands::git::RepoArgs),
    /// Manage pull requests
    #[cfg(feature = "git")]
    Pr(commands::git::PrArgs),
    /// Manage issues
    #[cfg(feature = "issue")]
    Issue(commands::issue::IssueArgs),
    /// Manage documents
    #[cfg(feature = "document")]
    Document(DocumentArgs),
    /// Manage space
    #[cfg(feature = "space")]
    Space(commands::space::SpaceArgs),
    /// Manage projects
    #[cfg(feature = "project")]
    Project(ProjectArgs),
    /// Manage users
    #[cfg(feature = "user")]
    User(UserArgs),
    /// Manage wikis
    #[cfg(feature = "wiki")]
    Wiki(WikiArgs),
    /// View activities
    #[cfg(feature = "project")]
    Activity(ActivityArgs),
    /// Manage teams
    #[cfg(feature = "team")]
    Team(TeamArgs),
    /// Manage stars
    #[cfg(all(feature = "star", feature = "star_writable"))]
    Star(StarArgs),
    /// View rate limit information
    #[cfg(feature = "rate-limit")]
    RateLimit(RateLimitArgs),
    /// Manage watchings
    #[cfg(feature = "watching")]
    Watching(WatchingCommand),
    /// Manage webhooks
    #[cfg(feature = "webhook")]
    Webhook(commands::webhook::WebhookArgs),
}

#[cfg(feature = "rate-limit")]
#[derive(clap::Args)]
struct RateLimitArgs {
    #[clap(subcommand)]
    command: RateLimitCommand,
}

#[tokio::main]
async fn main() -> commands::common::CliResult {
    use anyhow::Context;

    let Cli { command } = Cli::parse();

    let base_url =
        env::var("BACKLOG_BASE_URL").context("BACKLOG_BASE_URL environment variable not set")?;
    let api_key =
        env::var("BACKLOG_API_KEY").context("BACKLOG_API_KEY environment variable not set")?;

    let client = BacklogApiClient::new(&base_url)?.with_api_key(api_key);

    match command {
        #[cfg(feature = "git")]
        Commands::Repo(args) => commands::git::execute_repo(&client, args).await,
        #[cfg(feature = "git")]
        Commands::Pr(args) => commands::git::execute_pr(&client, args).await,
        #[cfg(feature = "issue")]
        Commands::Issue(args) => commands::issue::execute(&client, args).await,
        #[cfg(feature = "document")]
        Commands::Document(args) => commands::document::execute(&client, args).await,
        #[cfg(feature = "space")]
        Commands::Space(args) => commands::space::execute(&client, args).await,
        #[cfg(feature = "project")]
        Commands::Project(args) => commands::project::execute(&client, args).await,
        #[cfg(feature = "user")]
        Commands::User(args) => commands::user::execute(&client, args).await,
        #[cfg(feature = "wiki")]
        Commands::Wiki(args) => commands::wiki::execute(&client, args).await,
        #[cfg(feature = "project")]
        Commands::Activity(args) => commands::activity::execute(&client, args).await,
        #[cfg(feature = "team")]
        Commands::Team(args) => handle_team_command(client.team(), args).await,
        #[cfg(all(feature = "star", feature = "star_writable"))]
        Commands::Star(args) => handle_star_command(&client.star(), &args.command).await,
        #[cfg(feature = "rate-limit")]
        Commands::RateLimit(args) => handle_rate_limit_command(&client, args.command).await,
        #[cfg(feature = "watching")]
        Commands::Watching(args) => handle_watching_command(&client, args).await,
        #[cfg(feature = "webhook")]
        Commands::Webhook(args) => commands::webhook::execute(&client, args).await,
    }
}
