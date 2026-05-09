use crosspath_shared::Role;

pub fn render_index() -> String {
    let role_badges = [
        ("Admin", "Manage users and imports"),
        ("Analyst", "Journey, funnel, and cohort views"),
        ("Viewer", "Read-only dashboards"),
    ];

    let cards = role_badges
        .iter()
        .map(|(role, description)| {
            format!(
                r#"<section class="card"><div class="eyebrow">{}</div><h2>{}</h2><p>{}</p></section>"#,
                role, role, description
            )
        })
        .collect::<Vec<_>>()
        .join("");

    format!(
        r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8"/>
  <meta name="viewport" content="width=device-width, initial-scale=1"/>
  <title>CrossPath</title>
  <style>
    :root {{
      color-scheme: dark;
      --bg: #0b1020;
      --panel: #12192f;
      --panel-2: #17203a;
      --text: #eef3ff;
      --muted: #9bb0da;
      --accent: #62d4ff;
      --accent-2: #82f0b8;
      --border: rgba(255,255,255,0.08);
      font-family: Inter, ui-sans-serif, system-ui, -apple-system, BlinkMacSystemFont, sans-serif;
    }}
    body {{
      margin: 0;
      min-height: 100vh;
      background: radial-gradient(circle at top left, #18254d 0, var(--bg) 38%), var(--bg);
      color: var(--text);
    }}
    .shell {{
      max-width: 1180px;
      margin: 0 auto;
      padding: 32px 20px 48px;
    }}
    header {{
      display: flex;
      justify-content: space-between;
      align-items: end;
      gap: 16px;
      margin-bottom: 28px;
    }}
    h1 {{
      margin: 0;
      font-size: clamp(2rem, 4vw, 3.8rem);
      letter-spacing: -0.04em;
    }}
    .lede {{
      max-width: 60ch;
      color: var(--muted);
      line-height: 1.5;
    }}
    .grid {{
      display: grid;
      grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
      gap: 14px;
      margin: 22px 0 24px;
    }}
    .card {{
      background: linear-gradient(180deg, var(--panel), var(--panel-2));
      border: 1px solid var(--border);
      border-radius: 18px;
      padding: 18px;
      box-shadow: 0 20px 48px rgba(0,0,0,.2);
    }}
    .eyebrow {{
      color: var(--accent);
      text-transform: uppercase;
      letter-spacing: 0.12em;
      font-size: 0.73rem;
      margin-bottom: 10px;
    }}
    .metrics {{
      display: grid;
      grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
      gap: 14px;
    }}
    .metric strong {{
      display: block;
      font-size: 2rem;
      margin-top: 12px;
    }}
    pre {{
      overflow: auto;
      background: #080c16;
      border: 1px solid var(--border);
      border-radius: 16px;
      padding: 16px;
      color: #cfe2ff;
    }}
    a {{
      color: var(--accent-2);
    }}
  </style>
</head>
<body>
  <main class="shell">
    <header>
      <div>
        <div class="eyebrow">CrossPath</div>
        <h1>Customer Journey Analytics</h1>
      </div>
      <div class="lede">Offline-first analytics, segmented views, import validation, and journey metrics.</div>
    </header>
    <div class="grid">{cards}</div>
    <div class="metrics">
      <section class="card metric"><div class="eyebrow">API</div><strong>/api/dashboard</strong><p>Summary metrics and channel mix.</p></section>
      <section class="card metric"><div class="eyebrow">API</div><strong>/api/journeys</strong><p>Top stitched paths with friction hints.</p></section>
      <section class="card metric"><div class="eyebrow">API</div><strong>/api/imports</strong><p>Validation summaries for batch uploads.</p></section>
    </div>
    <section class="card" style="margin-top:14px">
      <div class="eyebrow">Starter Data</div>
      <pre id="payload">Loading dashboard snapshot...</pre>
    </section>
  </main>
  <script>
    fetch('/api/dashboard').then(r => r.json()).then(data => {{
      document.getElementById('payload').textContent = JSON.stringify(data, null, 2);
    }}).catch(() => {{
      document.getElementById('payload').textContent = 'Unable to load dashboard snapshot.';
    }});
  </script>
</body>
</html>"#,
        cards = cards
    )
}

#[allow(dead_code)]
pub fn default_role_label(role: &Role) -> &'static str {
    match role {
        Role::Admin => "admin",
        Role::Analyst => "analyst",
        Role::Viewer => "viewer",
    }
}
