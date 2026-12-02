//! Instalação: o `agent-dash.exe` baixado do release é o próprio instalador.
//!
//! Aberto fora do PATH (dois cliques no arquivo baixado, por exemplo), ele
//! pergunta a pasta, se copia para lá e põe a pasta no PATH do usuário
//! (`HKCU\Environment`, sem precisar de administrador). Daí em diante
//! `agent-dash` abre de qualquer terminal novo e a atualização automática
//! troca o executável instalado.

use crate::i18n::{t, tr};
use crate::update;
use std::io::{BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};

const EXE: &str = "agent-dash.exe";

/// Pasta padrão: `%LOCALAPPDATA%\Programs\agent-dash`, ou a de um agent-dash
/// que já esteja no PATH (reinstalar troca o que já existe).
pub fn default_dir() -> PathBuf {
    let path = std::env::var("PATH").unwrap_or_default() + ";" + &user_path().unwrap_or_default();
    for entry in path.split(';').filter(|e| !e.trim().is_empty()) {
        let dir = PathBuf::from(expand(entry.trim().trim_matches('"')));
        if dir.join(EXE).is_file() && !is_dev(&dir) {
            return dir;
        }
    }
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).or_else(dirs::data_local_dir).unwrap_or_else(|| PathBuf::from("C:\\"));
    base.join("Programs").join("agent-dash")
}

/// Executável de desenvolvimento (`cargo run`, `target\release`): nunca instala.
fn is_dev(p: &Path) -> bool {
    p.components().any(|c| c.as_os_str() == "target")
}

/// Este executável precisa ser instalado? Sim quando a pasta dele não está no
/// PATH do processo nem no PATH do usuário gravado no registro.
pub fn needed() -> bool {
    if !cfg!(windows) || std::env::var_os("AGENT_DASH_UPDATED").is_some() || std::env::var_os("AGENT_DASH_NO_INSTALL").is_some() {
        return false;
    }
    let Some(dir) = std::env::current_exe().ok().and_then(|e| long(&e).parent().map(Path::to_path_buf)) else {
        return false;
    };
    if is_dev(&dir) {
        return false;
    }
    let dir = dir.to_string_lossy();
    !contains(&std::env::var("PATH").unwrap_or_default(), &dir) && !contains(&user_path().unwrap_or_default(), &dir)
}

/// Assistente de um passo: pergunta a pasta, instala e oferece abrir o dashboard.
/// Devolve o código de saída do processo.
pub fn wizard() -> i32 {
    let own_console = own_console();
    println!("{}", tr!("agent-dash {} — instalação\n", "agent-dash {} — setup\n", update::VERSION));
    let default = default_dir();
    let dir = loop {
        println!("{}", t("Onde instalar? (Enter para aceitar)", "Where to install? (Enter to accept)"));
        print!("[{}]: ", default.display());
        let _ = std::io::stdout().flush();
        let Some(line) = read_line() else {
            return 1;
        };
        let typed = line.trim().trim_matches('"').trim();
        let dir = if typed.is_empty() { default.clone() } else { PathBuf::from(expand(typed)) };
        match install(&dir) {
            Ok(dir) => break dir,
            Err(e) => println!("\n  ✗ {e}\n"),
        }
    };
    println!("\n{}", tr!("Pronto! Abra um terminal novo e digite: agent-dash", "Done! Open a new terminal and type: agent-dash"));
    print!("\n{} ", t("Abrir o dashboard agora? [S/n]", "Open the dashboard now? [Y/n]"));
    let _ = std::io::stdout().flush();
    let answer = read_line().unwrap_or_default().trim().to_lowercase();
    if answer.is_empty() || answer.starts_with('s') || answer.starts_with('y') {
        return std::process::Command::new(dir.join(EXE)).status().map(|s| s.code().unwrap_or(0)).unwrap_or(1);
    }
    if own_console {
        // Aberto com dois cliques: a janela fecharia antes de dar para ler.
        print!("{}", t("Aperte Enter para fechar.", "Press Enter to close."));
        let _ = std::io::stdout().flush();
        let _ = read_line();
    }
    0
}

fn read_line() -> Option<String> {
    let mut s = String::new();
    (std::io::stdin().lock().read_line(&mut s).ok()? > 0).then_some(s)
}

/// Copia este executável para `dir` e põe a pasta no PATH do usuário.
/// Imprime cada passo. Devolve a pasta (absoluta).
pub fn install(dir: &Path) -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(dir).map_err(|e| tr!("não consegui criar {}: {e}", "could not create {}: {e}", dir.display()))?;
    let dir = long(dir);
    let target = dir.join(EXE);
    let same = std::fs::canonicalize(&target).ok().zip(std::fs::canonicalize(&exe).ok()).is_some_and(|(a, b)| a == b);
    if !same {
        let new = dir.join("agent-dash.new.exe");
        std::fs::copy(&exe, &new).map_err(|e| tr!("não consegui copiar para {}: {e}", "could not copy to {}: {e}", dir.display()))?;
        // A cópia herdaria a marca de "baixado da internet" do arquivo original.
        let _ = std::fs::remove_file(format!("{}:Zone.Identifier", new.display()));
        if let Err(e) = update::install(&new, &target, update::VERSION) {
            let _ = std::fs::remove_file(&new);
            return Err(e);
        }
    }
    println!("  ✓ {}", tr!("Instalado em {}", "Installed in {}", target.display()));
    let dir_s = dir.to_string_lossy().to_string();
    let current = user_path().map_err(|e| tr!("não consegui ler o PATH do usuário: {e}", "could not read the user PATH: {e}"))?;
    match with_dir(&current, &dir_s) {
        Some(p) => {
            set_user_path(&p).map_err(|e| tr!("não consegui gravar o PATH do usuário: {e}", "could not write the user PATH: {e}"))?;
            println!("  ✓ {}", t("Pasta adicionada ao PATH do usuário", "Folder added to the user PATH"));
        }
        None => println!("  ✓ {}", t("A pasta já estava no PATH do usuário", "The folder was already in the user PATH")),
    }
    Ok(dir)
}

/// `agent-dash --uninstall`: tira a pasta do PATH e apaga o executável
/// (depois que este processo sai, já que o Windows não apaga um exe em uso).
pub fn uninstall() -> Result<(), String> {
    let exe = long(&std::env::current_exe().map_err(|e| e.to_string())?);
    let dir = exe.parent().ok_or("sem pasta")?.to_path_buf();
    if is_dev(&dir) {
        return Err(t("este é um executável de desenvolvimento; nada a desinstalar", "this is a development build; nothing to uninstall").into());
    }
    // Só tira do PATH uma pasta que é só do agent-dash (não a .cargo\bin, por exemplo).
    let ours = std::fs::read_dir(&dir).map_err(|e| e.to_string())?.flatten().all(|e| {
        let n = e.file_name().to_string_lossy().to_lowercase();
        n.starts_with("agent-dash") && n.ends_with(".exe")
    });
    if !ours {
        return Err(tr!(
            "{} tem outros arquivos além do agent-dash; apague {} à mão (instalou pelo cargo? use `cargo uninstall agent-dash`)",
            "{} holds other files besides agent-dash; delete {} by hand (installed with cargo? use `cargo uninstall agent-dash`)",
            dir.display(),
            exe.display()
        ));
    }
    if let Some(p) = without_dir(&user_path().map_err(|e| e.to_string())?, &dir.to_string_lossy()) {
        set_user_path(&p).map_err(|e| e.to_string())?;
        println!("  ✓ {}", tr!("{} removida do PATH do usuário", "{} removed from the user PATH", dir.display()));
    }
    // Espera este processo sair, apaga os executáveis e a pasta (se ficou vazia).
    // `raw_arg`: o `cmd` não entende as aspas escapadas com `\"` que o `arg` gera.
    let script = format!("ping -n 3 127.0.0.1 >nul & del /q \"{0}\\agent-dash*.exe\" & rmdir \"{0}\"", dir.display());
    let mut cmd = std::process::Command::new("cmd");
    cmd.args(["/d", "/c"]);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::raw_arg(&mut cmd, &script);
    cmd
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    println!("  ✓ {}", tr!("{} será apagado em instantes", "{} will be deleted in a moment", exe.display()));
    Ok(())
}

/// Caminho completo e longo: `current_exe` pode vir no formato 8.3
/// (`ANTONI~1.000`), que não bate com o que está gravado no PATH.
fn long(p: &Path) -> PathBuf {
    std::fs::canonicalize(p).map(|c| strip_verbatim(&c)).unwrap_or_else(|_| p.to_path_buf())
}

/// `\\?\C:\x` (o que `canonicalize` devolve) -> `C:\x`.
fn strip_verbatim(p: &Path) -> PathBuf {
    let s = p.to_string_lossy();
    match s.strip_prefix(r"\\?\UNC\") {
        Some(rest) => PathBuf::from(format!(r"\\{rest}")),
        None => PathBuf::from(s.strip_prefix(r"\\?\").unwrap_or(&s).to_string()),
    }
}

/// Troca `%VAR%` pelo valor da variável (como o Windows faz com o PATH).
fn expand(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find('%') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        match after.find('%') {
            Some(j) if j > 0 => match std::env::var(&after[..j]) {
                Ok(v) => {
                    out.push_str(&v);
                    rest = &after[j + 1..];
                }
                Err(_) => {
                    out.push_str(&rest[i..i + 1 + j + 1]);
                    rest = &after[j + 1..];
                }
            },
            _ => {
                out.push('%');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Forma comparável de uma pasta do PATH: expandida, sem aspas, sem `\` no fim, minúscula.
fn norm(entry: &str) -> String {
    expand(entry.trim().trim_matches('"')).trim_end_matches(['\\', '/']).to_lowercase()
}

fn contains(path: &str, dir: &str) -> bool {
    let d = norm(dir);
    path.split(';').any(|e| !e.trim().is_empty() && norm(e) == d)
}

/// O PATH com `dir` no fim, ou `None` se ela já está lá.
fn with_dir(path: &str, dir: &str) -> Option<String> {
    if contains(path, dir) {
        return None;
    }
    // Mantém o `;` final, se havia: tirar a pasta depois devolve o PATH idêntico.
    Some(match path {
        "" => dir.to_string(),
        p if p.ends_with(';') => format!("{p}{dir};"),
        p => format!("{p};{dir}"),
    })
}

/// O PATH sem `dir`, ou `None` se ela não estava lá.
fn without_dir(path: &str, dir: &str) -> Option<String> {
    if !contains(path, dir) {
        return None;
    }
    let d = norm(dir);
    Some(path.split(';').filter(|e| e.trim().is_empty() || norm(e) != d).collect::<Vec<_>>().join(";"))
}

/// O console é só deste processo? (aberto com dois cliques, não de um terminal)
#[cfg(windows)]
fn own_console() -> bool {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetConsoleProcessList(list: *mut u32, count: u32) -> u32;
    }
    let mut pids = [0u32; 4];
    std::io::stdin().is_terminal() && unsafe { GetConsoleProcessList(pids.as_mut_ptr(), pids.len() as u32) } == 1
}

#[cfg(not(windows))]
fn own_console() -> bool {
    false
}

#[cfg(windows)]
mod reg {
    use std::ffi::c_void;

    type Hkey = *mut c_void;
    const HKEY_CURRENT_USER: Hkey = 0x8000_0001u32 as i32 as isize as Hkey;
    const KEY_READ: u32 = 0x20019;
    const KEY_SET_VALUE: u32 = 0x0002;
    const REG_EXPAND_SZ: u32 = 2;
    const ERROR_FILE_NOT_FOUND: i32 = 2;

    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn RegOpenKeyExW(key: Hkey, sub: *const u16, opts: u32, sam: u32, out: *mut Hkey) -> i32;
        fn RegQueryValueExW(key: Hkey, name: *const u16, res: *mut u32, ty: *mut u32, data: *mut u8, len: *mut u32) -> i32;
        fn RegSetValueExW(key: Hkey, name: *const u16, res: u32, ty: u32, data: *const u8, len: u32) -> i32;
        fn RegCloseKey(key: Hkey) -> i32;
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn SendMessageTimeoutW(hwnd: isize, msg: u32, w: usize, l: isize, flags: u32, timeout: u32, result: *mut usize) -> isize;
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    struct Key(Hkey);
    impl Drop for Key {
        fn drop(&mut self) {
            unsafe { RegCloseKey(self.0) };
        }
    }

    fn open(sam: u32) -> Result<Key, String> {
        let mut k: Hkey = std::ptr::null_mut();
        let rc = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, wide("Environment").as_ptr(), 0, sam, &mut k) };
        if rc != 0 { Err(format!("RegOpenKeyEx {rc}")) } else { Ok(Key(k)) }
    }

    /// PATH do usuário como está no registro (sem expandir os `%VAR%`).
    pub fn user_path() -> Result<String, String> {
        let key = open(KEY_READ)?;
        let name = wide("Path");
        let (mut ty, mut len) = (0u32, 0u32);
        let rc = unsafe { RegQueryValueExW(key.0, name.as_ptr(), std::ptr::null_mut(), &mut ty, std::ptr::null_mut(), &mut len) };
        if rc == ERROR_FILE_NOT_FOUND {
            return Ok(String::new());
        }
        if rc != 0 {
            return Err(format!("RegQueryValueEx {rc}"));
        }
        let mut buf = vec![0u16; (len as usize).div_ceil(2) + 1];
        let mut len = (buf.len() * 2) as u32;
        let rc = unsafe { RegQueryValueExW(key.0, name.as_ptr(), std::ptr::null_mut(), &mut ty, buf.as_mut_ptr().cast(), &mut len) };
        if rc != 0 {
            return Err(format!("RegQueryValueEx {rc}"));
        }
        let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Ok(String::from_utf16_lossy(&buf[..n]))
    }

    /// Grava o PATH do usuário (como REG_EXPAND_SZ, para os `%VAR%` seguirem
    /// valendo) e avisa os programas abertos, como o Explorer, da mudança.
    pub fn set_user_path(v: &str) -> Result<(), String> {
        let key = open(KEY_SET_VALUE)?;
        let data = wide(v);
        let rc = unsafe { RegSetValueExW(key.0, wide("Path").as_ptr(), 0, REG_EXPAND_SZ, data.as_ptr().cast(), (data.len() * 2) as u32) };
        if rc != 0 {
            return Err(format!("RegSetValueEx {rc}"));
        }
        const HWND_BROADCAST: isize = 0xffff;
        const WM_SETTINGCHANGE: u32 = 0x001A;
        const SMTO_ABORTIFHUNG: u32 = 0x0002;
        let env = wide("Environment");
        let mut r = 0usize;
        unsafe { SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, 0, env.as_ptr() as isize, SMTO_ABORTIFHUNG, 3000, &mut r) };
        Ok(())
    }
}

#[cfg(windows)]
use reg::{set_user_path, user_path};

#[cfg(not(windows))]
fn user_path() -> Result<String, String> {
    Ok(String::new())
}
#[cfg(not(windows))]
fn set_user_path(_: &str) -> Result<(), String> {
    Err("só no Windows".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pasta_entra_no_path_uma_vez() {
        assert_eq!(with_dir("", r"C:\a"), Some(r"C:\a".into()));
        assert_eq!(with_dir(r"C:\x;C:\y;", r"C:\a"), Some(r"C:\x;C:\y;C:\a;".into()));
        assert_eq!(with_dir(r"C:\x;C:\y", r"C:\a"), Some(r"C:\x;C:\y;C:\a".into()));
        assert_eq!(with_dir(r"C:\x;c:\A\;C:\y", r"C:\a"), None);
        assert_eq!(with_dir(r#"C:\x;"C:\a""#, r"C:\a"), None);
    }

    #[test]
    fn pasta_sai_do_path_sem_mexer_nas_outras() {
        assert_eq!(without_dir(r"%USERPROFILE%\bin;C:\a;C:\y", r"c:\a\"), Some(r"%USERPROFILE%\bin;C:\y".into()));
        assert_eq!(without_dir(r"C:\x;C:\y", r"C:\a"), None);
        // Instalar e desinstalar devolve o PATH idêntico.
        for p in [r"C:\x;C:\y;", r"C:\x;C:\y", r"C:\x;;C:\y"] {
            assert_eq!(without_dir(&with_dir(p, r"C:\a").unwrap(), r"C:\a").as_deref(), Some(p));
        }
    }

    #[test]
    fn variaveis_do_path_sao_expandidas_para_comparar() {
        unsafe { std::env::set_var("AGENT_DASH_TEST_DIR", r"C:\Users\fulano\AppData\Local") };
        assert!(contains(r"C:\x;%AGENT_DASH_TEST_DIR%\Programs\agent-dash", r"C:\Users\fulano\AppData\Local\Programs\agent-dash"));
        assert_eq!(expand("%NAO_EXISTE_XYZ%\\a"), "%NAO_EXISTE_XYZ%\\a");
        assert_eq!(expand("100%"), "100%");
    }

    #[test]
    fn caminho_verbatim_vira_caminho_normal() {
        assert_eq!(strip_verbatim(Path::new(r"\\?\C:\a\b")), PathBuf::from(r"C:\a\b"));
        assert_eq!(strip_verbatim(Path::new(r"\\?\UNC\srv\share")), PathBuf::from(r"\\srv\share"));
    }
}
