//! `--demo`: dados inventados no lugar do coletor, para tirar prints do README
//! sem expor sessões, pastas ou prompts reais. Nenhuma ação é executada.

use crate::collector::Ctl;
use crate::model::*;
use chrono::{Duration, Local};
use std::collections::BTreeMap;
use std::sync::mpsc::{Receiver, Sender};

/// Manda um snapshot novo a cada segundo (relógios andam) até receber `Quit`.
pub fn run(tx: Sender<Snapshot>, ctl: Receiver<Ctl>) {
    let mut tick = 0u64;
    loop {
        if tx.send(snapshot(tick)).is_err() {
            return;
        }
        tick += 1;
        match ctl.recv_timeout(std::time::Duration::from_secs(1)) {
            Ok(Ctl::Quit) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
            _ => {}
        }
    }
}

/// Pseudoaleatório determinístico, para os gráficos terem cara de dado real.
fn noise(seed: u64) -> u64 {
    let mut x = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    x ^= x >> 33;
    x.wrapping_mul(0xff51afd7ed558ccd) >> 40
}

fn tok(input: u64, cache_write: u64, cache_read: u64, output: u64) -> Tokens {
    Tokens { input, cache_write, cache_read, output }
}

fn scaled(t: Tokens, f: u64) -> Tokens {
    tok(t.input * f / 100, t.cache_write * f / 100, t.cache_read * f / 100, t.output * f / 100)
}

fn ev(min_ago: i64, kind: EventKind, text: &str) -> Event {
    Event { ts: Some(Local::now() - Duration::minutes(min_ago)), kind, text: text.into() }
}

fn usage(model: &str, base: Tokens, turns: u32, started_min_ago: i64, seed: u64, tools: &[(&str, u32)]) -> Usage {
    let now = Local::now();
    let now_min = now.timestamp().div_euclid(60);
    let per_minute = (0..60)
        .filter(|i| (60 - i) as i64 <= started_min_ago)
        .map(|i| (now_min - 59 + i as i64, noise(seed + i as u64) % 40_000 + if i % 7 == 0 { 60_000 } else { 0 }))
        .collect();
    let last = scaled(base, 3);
    Usage {
        tokens: base,
        by_model: BTreeMap::from([(model.to_string(), base)]),
        last_turn: last,
        turns,
        model: Some(model.into()),
        tool_counts: tools.iter().map(|(n, c)| (n.to_string(), *c)).collect(),
        per_minute,
        first_ts: Some(now - Duration::minutes(started_min_ago)),
        last_ts: Some(now - Duration::seconds(20)),
    }
}

#[allow(clippy::too_many_arguments)]
fn session(
    pid: u32,
    id: &str,
    name: &str,
    cwd: &str,
    status: &str,
    agent: Option<&str>,
    started_min_ago: i64,
    prompt: &str,
    u: Usage,
    events: Vec<Event>,
    cpu: f32,
    agents: (usize, usize),
    tasks: usize,
) -> SessionInfo {
    SessionInfo {
        pid: Some(pid),
        session_id: id.into(),
        name: name.into(),
        cwd: cwd.into(),
        status: status.into(),
        kind: "interactive".into(),
        agent: agent.map(Into::into),
        bg_id: None,
        pending: None,
        version: "2.4.1".into(),
        started_at: Some(Local::now() - Duration::minutes(started_min_ago)),
        alive: true,
        title: Some(name.into()),
        last_prompt: Some(prompt.into()),
        usage: u,
        agents_usage: tok(12_000, 48_000, 310_000, 9_500),
        events,
        transcript: None,
        cpu,
        mem: 380 * 1024 * 1024,
        procs: vec![
            ProcInfo { pid, name: "claude".into(), cpu, mem: 310 * 1024 * 1024, cmd: "claude".into(), depth: 0 },
            ProcInfo { pid: pid + 12, name: "node".into(), cpu: cpu / 3.0, mem: 70 * 1024 * 1024, cmd: "node mcp-server.js".into(), depth: 1 },
        ],
        agents_total: agents.0,
        agents_running: agents.1,
        tasks_running: tasks,
    }
}

pub fn snapshot(tick: u64) -> Snapshot {
    use EventKind::*;
    let now = Local::now();
    let opus = "claude-opus-5-5";
    let sonnet = "claude-sonnet-5-5";
    let gemini = "gemini-3-pro";

    let sessions = vec![
        session(
            41_208,
            "demo-0001",
            "api: paginação de pedidos",
            "~/projetos/loja-api",
            "busy",
            None,
            95,
            "adicione paginação por cursor no endpoint /pedidos e cubra com testes",
            usage(opus, tok(84_000, 410_000, 6_900_000, 120_000), 64, 95, tick, &[("Read", 41), ("Edit", 18), ("Bash", 23), ("Grep", 15), ("Agent", 3)]),
            vec![
                ev(14, Prompt, "adicione paginação por cursor no endpoint /pedidos e cubra com testes"),
                ev(13, Tool, "Grep  \"fn listar_pedidos\""),
                ev(12, Tool, "Read  src/pedidos/handler.rs"),
                ev(10, Tool, "Agent  explorar testes de integração existentes"),
                ev(7, Tool, "Edit  src/pedidos/handler.rs"),
                ev(5, Tool, "Bash  cargo test pedidos"),
                ev(4, Text, "3 testes novos passando; falta o caso de cursor inválido."),
                ev(1, Tool, "Edit  tests/pedidos_paginacao.rs"),
            ],
            23.5,
            (3, 1),
            1,
        ),
        session(
            39_877,
            "demo-0002",
            "web: tela de checkout",
            "~/projetos/loja-web",
            "idle",
            None,
            180,
            "o botão de pagar some no mobile, investiga",
            usage(sonnet, tok(52_000, 220_000, 3_100_000, 64_000), 38, 180, tick + 100, &[("Read", 22), ("Edit", 9), ("Bash", 11), ("Glob", 6)]),
            vec![
                ev(40, Prompt, "o botão de pagar some no mobile, investiga"),
                ev(38, Tool, "Glob  src/**/Checkout*.tsx"),
                ev(35, Tool, "Read  src/checkout/CheckoutFooter.tsx"),
                ev(30, Tool, "Edit  src/checkout/CheckoutFooter.tsx"),
                ev(28, Text, "Era um `position: fixed` sem safe-area. Corrigido e testado no viewport 375px."),
            ],
            0.4,
            (1, 0),
            0,
        ),
        session(
            42_310,
            "demo-0003",
            "infra: migrar CI",
            "~/projetos/plataforma",
            "busy",
            None,
            40,
            "migra o pipeline do Jenkins para GitHub Actions",
            usage(opus, tok(31_000, 160_000, 1_900_000, 41_000), 21, 40, tick + 200, &[("Read", 14), ("Write", 4), ("Bash", 9), ("Workflow", 1)]),
            vec![
                ev(38, Prompt, "migra o pipeline do Jenkins para GitHub Actions"),
                ev(30, Tool, "Read  Jenkinsfile"),
                ev(20, Tool, "Workflow  revisar jobs em paralelo"),
                ev(2, Tool, "Write  .github/workflows/ci.yml"),
            ],
            11.2,
            (4, 3),
            1,
        ),
        session(
            43_002,
            "demo-0004",
            "docs: guia de onboarding",
            "~/projetos/handbook",
            "idle",
            Some("Antigravity"),
            25,
            "resume o guia de onboarding em uma página",
            usage(gemini, tok(18_000, 0, 240_000, 22_000), 9, 25, tick + 300, &[]),
            vec![ev(25, Prompt, "resume o guia de onboarding em uma página"), ev(20, Text, "Pronto: ONBOARDING.md com 6 seções.")],
            0.2,
            (0, 0),
            0,
        ),
    ];

    let agent = |id: &str, ty: &str, desc: &str, wf: Option<&str>, s: &SessionInfo, running: bool, min_ago: i64, base: Tokens| AgentInfo {
        agent_id: id.into(),
        agent_type: ty.into(),
        description: desc.into(),
        workflow: wf.map(Into::into),
        session_id: s.session_id.clone(),
        session_name: s.name.clone(),
        running,
        usage: usage(sonnet, base, 12, min_ago, noise(id.len() as u64), &[("Read", 8), ("Grep", 5)]),
        events: vec![ev(min_ago, Prompt, desc), ev(1, Tool, "Read  src/lib.rs")],
        last_activity: Some(now - Duration::minutes(if running { 0 } else { min_ago / 2 })),
    };
    let (s0, s1, s2) = (&sessions[0], &sessions[1], &sessions[2]);
    let agents = vec![
        agent("a1f3", "Explore", "explorar testes de integração existentes", None, s0, true, 10, tok(9_000, 40_000, 280_000, 6_000)),
        agent("a2c9", "general-purpose", "levantar uso do campo `offset` nos clientes", None, s0, false, 30, tok(5_000, 21_000, 140_000, 3_100)),
        agent("a3b0", "code-reviewer", "revisar diff de paginação", None, s0, false, 60, tok(4_000, 18_000, 90_000, 2_200)),
        agent("b1d4", "general-purpose", "reproduzir bug no Safari iOS", None, s1, false, 35, tok(7_000, 30_000, 200_000, 4_800)),
        agent("c1e7", "general-purpose", "converter job build", Some("migrar-ci"), s2, true, 20, tok(6_000, 25_000, 150_000, 4_000)),
        agent("c2e8", "general-purpose", "converter job deploy", Some("migrar-ci"), s2, true, 20, tok(5_500, 24_000, 130_000, 3_600)),
        agent("c3e9", "general-purpose", "converter job release", Some("migrar-ci"), s2, true, 20, tok(5_200, 22_000, 120_000, 3_300)),
        agent("c4f0", "Explore", "mapear segredos usados no Jenkins", None, s2, false, 35, tok(3_000, 12_000, 60_000, 1_500)),
    ];

    let task = |id: &str, kind: TaskKind, desc: &str, cmd: Option<&str>, status: TaskStatus, s: &SessionInfo, min_ago: i64| TaskInfo {
        id: id.into(),
        kind,
        description: desc.into(),
        command: cmd.map(Into::into),
        status: status.clone(),
        started: Some(now - Duration::minutes(min_ago)),
        ended: matches!(status, TaskStatus::Done(_)).then(|| now - Duration::minutes(min_ago / 2)),
        output_file: None,
        session_id: s.session_id.clone(),
        session_name: s.name.clone(),
    };
    let tasks = vec![
        task("bash_7", TaskKind::Shell, "servidor de dev", Some("cargo watch -x run"), TaskStatus::Running, s0, 50),
        task("mon_2", TaskKind::Monitor, "esperar CI do PR #42", Some("gh run watch"), TaskStatus::Running, s2, 8),
        task("bash_3", TaskKind::Shell, "build de produção", Some("npm run build"), TaskStatus::Done("completed".into()), s1, 30),
        task("wf_1", TaskKind::Workflow, "migrar-ci", None, TaskStatus::Running, s2, 20),
    ];

    // Histórico de 30 dias, com fins de semana mais fracos.
    let today = now.date_naive();
    let mut daily = BTreeMap::new();
    let mut daily_by_agent = BTreeMap::new();
    let mut daily_by_model = BTreeMap::new();
    let mut daily_sessions = BTreeMap::new();
    for d in 0..30u64 {
        let day = today - Duration::days(d as i64);
        let weekend = matches!(day.format("%u").to_string().as_str(), "6" | "7");
        let f = if weekend { 15 } else { 60 + noise(d) % 80 };
        let claude_opus = scaled(tok(90_000, 500_000, 9_000_000, 140_000), f);
        let claude_sonnet = scaled(tok(40_000, 200_000, 3_000_000, 60_000), f / 2 + 10);
        let ag = scaled(tok(20_000, 0, 300_000, 25_000), noise(d + 99) % 100);
        let mut claude = claude_opus;
        claude.add(&claude_sonnet);
        let mut all = claude;
        all.add(&ag);
        daily.insert(day, all);
        daily_by_agent.insert(day, BTreeMap::from([(CLAUDE.to_string(), claude), ("Antigravity".to_string(), ag)]));
        daily_by_model.insert(
            day,
            BTreeMap::from([
                (CLAUDE.to_string(), BTreeMap::from([(opus.to_string(), claude_opus), (sonnet.to_string(), claude_sonnet)])),
                ("Antigravity".to_string(), BTreeMap::from([(gemini.to_string(), ag)])),
            ]),
        );
        daily_sessions.insert(day, BTreeMap::from([(CLAUDE.to_string(), (3 + noise(d) % 6) as usize), ("Antigravity".to_string(), (noise(d) % 3) as usize)]));
    }

    let pm = |seed: u64, scale: u64| -> Vec<u64> { (0..60u64).map(|i| (noise(seed + i + tick / 10) % 50_000 + 10_000) * scale / 100).collect() };
    let pm_claude = pm(1, 100);
    let pm_ag = pm(500, 15);
    let per_minute = pm_claude.iter().zip(&pm_ag).map(|(a, b)| a + b).collect();

    let cores = (0..8u64).map(|i| (noise(i + tick) % 60) as f32 + 5.0).collect::<Vec<f32>>();
    Snapshot {
        res: Resources {
            cpu: cores.iter().sum::<f32>() / cores.len() as f32,
            cores,
            mem_used: 11 * 1024 * 1024 * 1024,
            mem_total: 32 * 1024 * 1024 * 1024,
            swap_used: 512 * 1024 * 1024,
            swap_total: 4 * 1024 * 1024 * 1024,
            net_rx: 180_000 + noise(tick) % 90_000,
            net_tx: 40_000 + noise(tick + 7) % 20_000,
            uptime: 3 * 86_400 + 5 * 3_600,
        },
        sessions,
        agents,
        tasks,
        daily,
        daily_by_agent,
        daily_by_model,
        daily_sessions,
        per_minute,
        per_minute_by_agent: BTreeMap::from([(CLAUDE.to_string(), pm_claude), ("Antigravity".to_string(), pm_ag)]),
        history_done: 1,
        history_total: 1,
        loaded: true,
        repos: vec!["~/projetos/loja-api".into(), "~/projetos/loja-web".into(), "~/projetos/plataforma".into()],
        notices: vec![],
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn snapshot_coerente() {
        let s = super::snapshot(0);
        assert_eq!(s.per_minute.len(), 60);
        assert_eq!(s.daily.len(), 30);
        // Todo agente e task aponta para uma sessão existente.
        for id in s.agents.iter().map(|a| &a.session_id).chain(s.tasks.iter().map(|t| &t.session_id)) {
            assert!(s.sessions.iter().any(|x| &x.session_id == id));
        }
    }
}
