//! This module handles rendering contributor cards as PNG images.

use std::path::Path;

use anyhow::{bail, Result};
use serde::Deserialize;
use tracing::{debug, info};

use super::svg_template;

/// Contributor data structure matching the database query output.
#[derive(Debug, Deserialize)]
pub struct Contributor {
    pub id: i64,
    pub login: String,
    pub contributions: Contributions,
    pub repositories: Vec<String>,
    pub years: Vec<i32>,
    pub first_contribution: Option<FirstContribution>,
}

#[derive(Debug, Deserialize)]
pub struct Contributions {
    pub total: i64,
    pub by_kind: ContributionsByKind,
}

#[derive(Debug, Deserialize)]
pub struct ContributionsByKind {
    pub commit: i64,
    pub issue: i64,
    pub pull_request: i64,
}

#[derive(Debug, Deserialize)]
pub struct FirstContribution {
    pub kind: String,
    pub owner: String,
    pub repository: String,
    pub sha: Option<String>,
    pub number: Option<i64>,
    pub title: String,
    pub ts: i64,
}

/// Render a contributor card as a PNG image.
pub async fn render_card(
    contributor_json: &Option<String>,
    username: &str,
    output_path: &Path,
) -> Result<()> {
    let Some(json) = contributor_json else {
        return render_not_found_card(username, output_path);
    };

    let contributor: Contributor = serde_json::from_str(json)?;
    render_contributor_card(&contributor, output_path).await
}

/// Render card for a contributor with contributions.
async fn render_contributor_card(contributor: &Contributor, output_path: &Path) -> Result<()> {
    info!("rendering card for contributor: {}", contributor.login);
    
    // Fetch GitHub avatar
    let avatar_url = format!("https://avatars.githubusercontent.com/u/{}", contributor.id);
    debug!("fetching avatar from: {}", avatar_url);
    let avatar_data_uri = fetch_avatar_as_data_uri(&avatar_url).await?;
    
    // Format first contribution
    let first_contrib_text = contributor.first_contribution.as_ref().map(|fc| {
        format!("{} in {}/{}", fc.title, fc.owner, fc.repository)
    });
    
    // Generate SVG
    let svg_content = svg_template::generate_card_svg(
        &contributor.login,
        &avatar_data_uri,
        contributor.contributions.total,
        contributor.contributions.by_kind.commit,
        contributor.contributions.by_kind.issue,
        contributor.contributions.by_kind.pull_request,
        &contributor.years,
        &contributor.repositories,
        first_contrib_text.as_deref(),
    );
    
    // Render SVG to PNG
    render_svg_to_png(&svg_content, output_path)?;
    
    Ok(())
}

/// Render card for a user who is not a contributor.
fn render_not_found_card(username: &str, output_path: &Path) -> Result<()> {
    info!("rendering not-found card for: {}", username);
    
    // Generate simple SVG for not found case
    let svg_content = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<svg width="1720" height="2400" viewBox="0 0 1720 2400" xmlns="http://www.w3.org/2000/svg">
  <defs>
    <style>
      .title {{ font-family: system-ui, -apple-system, sans-serif; font-size: 64px; font-weight: 600; fill: #383838; }}
      .message {{ font-family: system-ui, -apple-system, sans-serif; font-size: 40px; font-weight: 400; fill: #6c757d; }}
    </style>
  </defs>
  
  <rect width="1720" height="2400" fill="#f0f0f0"/>
  <rect x="60" y="60" width="1600" height="2280" fill="#ffffff" stroke="rgba(0, 0, 0, 0.25)" stroke-width="1"/>
  
  <text x="860" y="1100" class="title" text-anchor="middle">No Contributions Found</text>
  <text x="860" y="1200" class="message" text-anchor="middle">User "{username}" has no contributions</text>
  <text x="860" y="1280" class="message" text-anchor="middle">in the specified organizations</text>
</svg>"#,
        username = username
    );
    
    render_svg_to_png(&svg_content, output_path)?;
    Ok(())
}

/// Fetch avatar image and convert to data URI.
async fn fetch_avatar_as_data_uri(url: &str) -> Result<String> {
    let client = reqwest::Client::builder()
        .user_agent("contribcard-cli")
        .build()?;
    
    let response = client.get(url).send().await?;
    
    if !response.status().is_success() {
        bail!("failed to fetch avatar: {}", response.status());
    }
    
    let image_bytes = response.bytes().await?;
    let base64_data = base64_encode(&image_bytes);
    
    Ok(format!("data:image/png;base64,{}", base64_data))
}

/// Base64 encode bytes.
fn base64_encode(bytes: &[u8]) -> String {
    use std::io::Write;
    let mut buf = Vec::new();
    {
        let mut encoder = base64::write::EncoderWriter::new(&mut buf, &base64::engine::general_purpose::STANDARD);
        encoder.write_all(bytes).unwrap();
    }
    String::from_utf8(buf).unwrap()
}

/// Render SVG content to PNG file.
fn render_svg_to_png(svg_content: &str, output_path: &Path) -> Result<()> {
    debug!("parsing SVG...");
    
    // Parse SVG
    let options = usvg::Options::default();
    let tree = usvg::Tree::from_str(svg_content, &options)?;
    
    // Get size
    let size = tree.size();
    let width = size.width() as u32;
    let height = size.height() as u32;
    
    debug!("rendering PNG ({}x{})...", width, height);
    
    // Create pixmap
    let mut pixmap = tiny_skia::Pixmap::new(width, height)
        .ok_or_else(|| anyhow::anyhow!("failed to create pixmap"))?;
    
    // Render
    resvg::render(&tree, tiny_skia::Transform::default(), &mut pixmap.as_mut());
    
    // Save PNG
    pixmap.save_png(output_path)?;
    
    Ok(())
}
