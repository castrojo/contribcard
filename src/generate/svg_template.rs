//! SVG template for contributor cards with Kubernetes theme.

/// Generate SVG card with Kubernetes theme matching website design.
/// Dimensions: 1720x2400px to match the screenshots.
pub fn generate_card_svg(
    username: &str,
    avatar_data_uri: &str,
    total_contributions: i64,
    commits: i64,
    issues: i64,
    pull_requests: i64,
    years: &[i32],
    repositories: &[String],
    first_contribution: Option<&str>,
) -> String {
    let years_badges = generate_year_badges(years);
    let repo_list = generate_repository_list(repositories);
    let first_contrib_section = generate_first_contribution_section(first_contribution);
    
    format!(r#"<?xml version="1.0" encoding="UTF-8"?>
<svg width="1720" height="2400" viewBox="0 0 1720 2400" xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink">
  <defs>
    <style>
      @import url('https://fonts.googleapis.com/css2?family=Inter:wght@400;600;700&amp;display=swap');
      
      .card-bg {{ fill: #303030; }}
      .decorator-1 {{ fill: #0086FF; }}
      .decorator-2 {{ fill: #80C2FF; }}
      .white-bg {{ fill: #ffffff; }}
      .card-border {{ stroke: rgba(0, 0, 0, 0.25); stroke-width: 1; fill: none; }}
      
      .title {{ font-family: 'Inter', system-ui, -apple-system, sans-serif; font-size: 60px; font-weight: 600; fill: #383838; }}
      .subtitle {{ font-family: 'Inter', system-ui, -apple-system, sans-serif; font-size: 48px; font-weight: 400; fill: #383838; }}
      .username {{ font-family: 'Inter', system-ui, -apple-system, sans-serif; font-size: 52px; font-weight: 700; fill: #383838; }}
      .stat-label {{ font-family: 'Inter', system-ui, -apple-system, sans-serif; font-size: 32px; font-weight: 400; fill: #6c757d; }}
      .stat-value {{ font-family: 'Inter', system-ui, -apple-system, sans-serif; font-size: 36px; font-weight: 600; fill: #383838; }}
      .badge-text {{ font-family: 'Inter', system-ui, -apple-system, sans-serif; font-size: 28px; font-weight: 600; fill: #383838; }}
      .repo-text {{ font-family: 'Inter', system-ui, -apple-system, sans-serif; font-size: 28px; font-weight: 400; fill: #383838; }}
      .section-title {{ font-family: 'Inter', system-ui, -apple-system, sans-serif; font-size: 40px; font-weight: 600; fill: #383838; }}
      .contrib-title {{ font-family: 'Inter', system-ui, -apple-system, sans-serif; font-size: 28px; font-weight: 400; fill: #383838; }}
      
      .card-shadow {{ filter: drop-shadow(0px 6px 10px rgba(0, 0, 0, 0.15)); }}
    </style>
    
    <!-- Avatar mask -->
    <clipPath id="avatar-clip">
      <circle cx="430" cy="430" r="215"/>
    </clipPath>
    
    <!-- Texture pattern -->
    <pattern id="texture" x="0" y="0" width="256" height="256" patternUnits="userSpaceOnUse">
      <image xlink:href="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAQAAAAECAYAAACp8Z5+AAAAIklEQVQIW2NkYGD4z8DAwMgABXAGjgEyQQZYBsgEGWAZAACVPAYBz3H2fgAAAABJRU5ErkJggg==" width="4" height="4" opacity="0.15"/>
    </pattern>
  </defs>
  
  <!-- Background with texture -->
  <rect width="1720" height="2400" class="card-bg"/>
  <rect width="1720" height="2400" fill="url(#texture)"/>
  
  <!-- Decorator border -->
  <g>
    <!-- Outer decorator -->
    <rect x="60" y="60" width="1600" height="2280" class="decorator-1" rx="8"/>
    
    <!-- Vertical band -->
    <rect x="532" y="60" width="656" height="2280" class="decorator-2"/>
    
    <!-- Horizontal bands -->
    <rect x="60" y="704" width="1600" height="892" class="decorator-2"/>
  </g>
  
  <!-- Main content card -->
  <g transform="translate(80, 80)">
    <rect width="1560" height="2240" class="white-bg card-shadow" rx="0"/>
    <rect width="1560" height="2240" class="card-border" rx="0"/>
    
    <!-- Header with Kubernetes logo -->
    <g transform="translate(0, 0)">
      <rect width="1560" height="140" fill="#ffffff"/>
      <rect width="1560" height="140" class="card-border"/>
      
      <!-- Kubernetes logo placeholder / title -->
      <text x="780" y="95" class="title" text-anchor="middle">KUBERNETES</text>
    </g>
    
    <!-- Avatar section -->
    <g transform="translate(780, 320)">
      <circle cx="0" cy="0" r="220" fill="#ffffff" filter="drop-shadow(0px 0px 8px rgba(0, 0, 0, 0.4))"/>
      <image xlink:href="{avatar_data_uri}" x="-215" y="-215" width="430" height="430" clip-path="url(#avatar-clip)" transform="translate(-780, -320)"/>
    </g>
    
    <!-- Username -->
    <text x="780" y="600" class="username" text-anchor="middle">{username}</text>
    
    <!-- Total contributions -->
    <g transform="translate(780, 700)">
      <text x="0" y="0" class="title" text-anchor="middle">{total_contributions}</text>
      <text x="0" y="60" class="subtitle" text-anchor="middle">contributions</text>
    </g>
    
    <!-- Contribution breakdown -->
    <g transform="translate(150, 900)">
      <!-- Card container -->
      <rect x="0" y="0" width="1260" height="180" fill="#ffffff" class="card-border"/>
      
      <!-- Commits -->
      <g transform="translate(100, 60)">
        <text x="0" y="0" class="stat-label" text-anchor="start">commits</text>
        <text x="0" y="50" class="stat-value" text-anchor="start">{commits}</text>
      </g>
      
      <!-- Issues -->
      <g transform="translate(520, 60)">
        <text x="0" y="0" class="stat-label" text-anchor="start">issues</text>
        <text x="0" y="50" class="stat-value" text-anchor="start">{issues}</text>
      </g>
      
      <!-- Pull requests -->
      <g transform="translate(900, 60)">
        <text x="0" y="0" class="stat-label" text-anchor="start">pull requests</text>
        <text x="0" y="50" class="stat-value" text-anchor="start">{pull_requests}</text>
      </g>
    </g>
    
    <!-- Years section -->
    <g transform="translate(150, 1140)">
      <text x="0" y="0" class="section-title" text-anchor="start">Years</text>
      <g transform="translate(0, 60)">
        {years_badges}
      </g>
    </g>
    
    <!-- Repositories section -->
    <g transform="translate(150, 1380)">
      <text x="0" y="0" class="section-title" text-anchor="start">Repositories</text>
      <g transform="translate(0, 60)">
        {repo_list}
      </g>
    </g>
    
    <!-- First contribution section -->
    {first_contrib_section}
    
    <!-- Phippy footer image placeholder -->
    <g transform="translate(780, 2060)">
      <text x="0" y="0" class="subtitle" text-anchor="middle" fill="#6c757d">🐙 Kubernetes Contributor</text>
    </g>
  </g>
</svg>"#,
        username = username,
        avatar_data_uri = avatar_data_uri,
        total_contributions = total_contributions,
        commits = commits,
        issues = issues,
        pull_requests = pull_requests,
        years_badges = years_badges,
        repo_list = repo_list,
        first_contrib_section = first_contrib_section,
    )
}

/// Generate year badges.
fn generate_year_badges(years: &[i32]) -> String {
    let mut badges = String::new();
    let max_badges = 10.min(years.len());
    
    for (i, year) in years.iter().take(max_badges).enumerate() {
        let x = (i % 5) * 240;
        let y = (i / 5) * 70;
        badges.push_str(&format!(
            r#"<g transform="translate({x}, {y})">
          <rect width="200" height="50" fill="#ffffff" stroke="rgba(0, 0, 0, 0.25)" stroke-width="1" rx="4"/>
          <text x="100" y="35" class="badge-text" text-anchor="middle">{year}</text>
        </g>
        "#,
            x = x,
            y = y,
            year = year
        ));
    }
    
    if years.len() > max_badges {
        let remaining = years.len() - max_badges;
        badges.push_str(&format!(
            r#"<text x="1200" y="35" class="badge-text" text-anchor="start">+{remaining} more</text>"#,
            remaining = remaining
        ));
    }
    
    badges
}

/// Generate repository list.
fn generate_repository_list(repositories: &[String]) -> String {
    let mut list = String::new();
    let max_repos = 15.min(repositories.len());
    
    for (i, repo) in repositories.iter().take(max_repos).enumerate() {
        let y = i * 45;
        list.push_str(&format!(
            r#"<text x="0" y="{y}" class="repo-text" text-anchor="start">• {repo}</text>
        "#,
            y = y,
            repo = repo
        ));
    }
    
    if repositories.len() > max_repos {
        let remaining = repositories.len() - max_repos;
        let y = max_repos * 45;
        list.push_str(&format!(
            r#"<text x="0" y="{y}" class="repo-text" text-anchor="start">• ... and {remaining} more</text>"#,
            y = y,
            remaining = remaining
        ));
    }
    
    list
}

/// Generate first contribution section.
fn generate_first_contribution_section(first_contribution: Option<&str>) -> String {
    if let Some(contrib) = first_contribution {
        format!(
            r#"<g transform="translate(150, 1800)">
      <text x="0" y="0" class="section-title" text-anchor="start">First Contribution</text>
      <g transform="translate(0, 60)">
        <rect width="1260" height="120" fill="#ffffff" class="card-border"/>
        <text x="40" y="65" class="contrib-title" text-anchor="start">{contrib}</text>
      </g>
    </g>"#,
            contrib = contrib
        )
    } else {
        String::new()
    }
}
