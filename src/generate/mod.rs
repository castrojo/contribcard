//! This module defines the functionality of the generate CLI subcommand.

use std::path::PathBuf;

use anyhow::{Context, Result};
use duckdb::{AccessMode, Config, Connection};
use tracing::{info, instrument};

use crate::build::{db, github, settings::Settings};
use crate::GenerateArgs;

mod render;
mod svg_template;

/// Generate a contributor card PNG image.
#[instrument(skip_all)]
pub(crate) async fn generate(args: &GenerateArgs) -> Result<()> {
    info!("generating contributor card for {}...", args.username);

    // Setup cache directory
    let cache_dir = setup_cache_dir()?;
    
    // Create settings from CLI arguments
    let settings = Settings {
        name: String::new(),
        organizations: args.organizations.clone(),
        repositories: vec![],
    };

    // Setup cache database
    let cache_db_file = setup_cache_db(&cache_dir, &args.username)?;

    // Collect contributions from GitHub
    info!("collecting contributions from GitHub...");
    let collector = github::Collector::new(&cache_db_file)?;
    collector.collect_contributions(&settings).await?;

    // Prepare contributions table
    let contribs_db = prepare_contributions_table(&cache_db_file)?;

    // Query contributor data
    let contributor_json = get_contributor_data(&contribs_db, &args.username)?;

    // Determine output path
    let output_path = args.output.clone().unwrap_or_else(|| {
        let orgs = args.organizations.join("-");
        PathBuf::from(format!("{}-{}.png", args.username, orgs))
    });

    // Render card to PNG
    render::render_card(&contributor_json, &args.username, &output_path).await?;

    info!("contributor card saved to: {}", output_path.display());
    Ok(())
}

/// Setup cache directory.
fn setup_cache_dir() -> Result<PathBuf> {
    let cache_dir = dirs::cache_dir()
        .context("cache directory not found")?
        .join("contribcard");
    
    std::fs::create_dir_all(&cache_dir)?;
    Ok(cache_dir)
}

/// Setup cache database.
fn setup_cache_db(cache_dir: &std::path::Path, name: &str) -> Result<String> {
    let cache_db_file = cache_dir.join(format!("{name}.db"));
    let cache_db_url = format!("file://{}", cache_db_file.display());
    
    // Initialize database tables if needed
    let conn = Connection::open(&cache_db_url)?;
    conn.execute_batch(db::CREATE_COMMIT_TABLE)?;
    conn.execute_batch(db::CREATE_ISSUE_TABLE)?;
    conn.execute_batch(db::CREATE_PULL_REQUEST_TABLE)?;
    
    Ok(cache_db_url)
}

/// Prepare contributions table from cache database.
fn prepare_contributions_table(cache_db_url: &str) -> Result<Connection> {
    let conn = Config::default()
        .access_mode(AccessMode::ReadOnly)?
        .open(cache_db_url)?;
    
    conn.execute_batch(db::CREATE_CONTRIBUTION_TABLE)?;
    conn.execute_batch(db::LOAD_CONTRIBUTIONS_FROM_CACHE)?;
    
    Ok(conn)
}

/// Get contributor data from database.
fn get_contributor_data(conn: &Connection, username: &str) -> Result<Option<String>> {
    let query = format!("
        SELECT json_object(
            'id', author_id,
            'login', author_login,
            'contributions', (
                SELECT json_object(
                    'total', (
                        SELECT count(*)
                        FROM contribution
                        WHERE author_id = contributor.author_id
                    ),
                    'by_kind', (
                        SELECT json_object(
                            'commit', (
                                SELECT count(*)
                                FROM contribution
                                WHERE kind = 'commit'
                                AND author_id = contributor.author_id
                            ),
                            'issue', (
                                SELECT count(*)
                                FROM contribution
                                WHERE kind = 'issue'
                                AND author_id = contributor.author_id
                            ),
                            'pull_request', (
                                SELECT count(*)
                                FROM contribution
                                WHERE kind = 'pull_request'
                                AND author_id = contributor.author_id
                            )
                        )
                    )
                )
            ),
            'repositories', (
                SELECT list(
                    format('{{}}/{{}}', owner, repository)
                    ORDER BY total DESC, owner ASC, repository ASC
                )
                FROM (
                    SELECT DISTINCT owner, repository, count(*) AS total
                    FROM contribution
                    WHERE author_id = contributor.author_id
                    GROUP BY owner, repository
                )
            ),
            'years', (
                SELECT list_reverse_sort(list(DISTINCT extract('year' FROM ts)))
                FROM contribution
                WHERE author_id = contributor.author_id
            ),
            'first_contribution', (
                SELECT json_object(
                    'kind', kind,
                    'owner', owner,
                    'repository', repository,
                    'sha', sha,
                    'number', number,
                    'title', title,
                    'ts', extract('epoch' FROM ts)::BIGINT
                ) FROM contribution
                WHERE author_id = contributor.author_id
                ORDER BY ts ASC, owner ASC, repository ASC, title ASC, number ASC, sha ASC
                LIMIT 1
            )
        ) AS summary
        FROM (
            SELECT author_id, first(author_login ORDER BY ts DESC) as author_login
            FROM contribution
            WHERE LOWER(author_login) = LOWER(?)
            GROUP BY author_id
        ) AS contributor
    ");
    
    let result = conn.query_row(&query, [username], |row| row.get::<_, Option<String>>(0));
    
    match result {
        Ok(data) => Ok(data),
        Err(duckdb::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.into()),
    }
}
