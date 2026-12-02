# agent-dash: instalação e uso

Guia para ter o `agent-dash` no próprio PC. Para só usar, basta o executável pronto (seção 3.1):
não precisa de Rust nem de Git.
Para detalhes de funcionamento (de onde vêm os dados, como os tokens são contados), veja o [README](README.md).

## 1. O que você precisa

| Requisito | Por quê | Como conferir |
|---|---|---|
| **Windows 10 ou 11**, ou **Linux x86_64** | O dashboard nasceu no Windows. No Linux ele roda (pacotes na seção 3.3), mas copiar (`c`), abrir no Explorer/Bloco de Notas (`e`, `o`) e "aba nova" ainda não funcionam. macOS não é suportado. | — |
| **Claude Code** instalado e no PATH | É ele que o dashboard monitora e abre. | `claude --version` |
| **Git** (só para compilar) | Para baixar o repositório (seção 3.2). | `git --version` |
| **Rust 1.88 ou mais novo, pelo rustup** (só para compilar) | Para compilar (seção 3.2). Ter "algum" Rust não basta: a seção 2 mostra como conferir. | `where.exe cargo` e `rustc -vV` |
| **Windows Terminal** (recomendado) | Cores, símbolos e a opção "aba nova" funcionam melhor nele. Sem ele, "aba nova" abre uma janela de console comum. | `wt --version` |

Com o toolchain GNU, não precisa de Visual Studio nem de MinGW.

## 2. Preparar o Rust

> Só para quem vai compilar (seção 3.2). Para usar o executável pronto, pule para a
> [seção 3.1](#31-baixar-o-executável-recomendado).

O agent-dash compila com o Rust na variante **GNU** (`x86_64-pc-windows-gnu`), que não depende do
Visual Studio. A variante **MSVC** também funciona, mas só se o Visual Studio tiver o componente
"Desenvolvimento para desktop com C++". Ter o Visual Studio instalado sem esse componente não basta:
falta o linker (`link.exe`) e o Windows SDK.

### 2.1 Descubra o que você tem

Abra um PowerShell **novo** e rode:

```powershell
where.exe cargo
rustc -vV | Select-String host
```

No PowerShell, `where` sozinho é outro comando; use `where.exe`.

Compare com a tabela de cima para baixo e pare na primeira linha que bater:

| O que aparece | Situação | O que fazer |
|---|---|---|
| `where.exe` não encontra `cargo` | Sem Rust | [2.2](#22-instalar-o-rustup-com-o-toolchain-gnu) |
| A primeira linha é `C:\Program Files\Rust ...\bin\cargo.exe` | Rust do instalador MSI. Vem na variante MSVC, sem rustup, e não dá para trocar de variante | [2.3](#23-rust-instalado-pelo-msi) |
| A primeira linha é `...\.cargo\bin\cargo.exe` e `host: x86_64-pc-windows-msvc` | rustup na variante MSVC | [2.4](#24-rustup-na-variante-msvc) |
| A primeira linha é `...\.cargo\bin\cargo.exe` e `host: x86_64-pc-windows-gnu` | Pronto | Siga para a [3.2](#32-compilar-a-partir-do-código) |

### 2.2 Instalar o rustup com o toolchain GNU

1. Baixe o `rustup-init.exe` (64-bit) em <https://rustup.rs>.
2. Rode no PowerShell, na pasta onde baixou:

   ```powershell
   .\rustup-init.exe -y --default-host x86_64-pc-windows-gnu
   ```

   O `--default-host x86_64-pc-windows-gnu` escolhe a variante que compila sem o Visual Studio C++.
   Não precisa de administrador: tudo vai para `%USERPROFILE%\.cargo` e `%USERPROFILE%\.rustup`.
3. **Feche e abra o terminal** e repita a conferência da [2.1](#21-descubra-o-que-você-tem). Tem que dar
   `.cargo\bin` e `host: x86_64-pc-windows-gnu`.

### 2.3 Rust instalado pelo MSI

O instalador MSI coloca o Rust no PATH do **sistema**. O rustup coloca `%USERPROFILE%\.cargo\bin` no PATH
do **usuário**. O Windows monta o PATH com o do sistema primeiro, então, com os dois instalados, o
`cargo` do MSI continua sendo o usado e o build falha do mesmo jeito.

1. Desinstale o Rust do MSI em **Configurações > Apps > Aplicativos instalados**. A entrada se chama
   algo como "Rust 1.99 (MSVC 64-bit)".
2. Siga a [2.2](#22-instalar-o-rustup-com-o-toolchain-gnu). Se instalar o rustup antes de desinstalar o
   MSI, o `rustup-init` avisa que já existe outro Rust; com `-y` ele instala mesmo assim.
3. Repita a conferência da [2.1](#21-descubra-o-que-você-tem) num terminal novo.

Se não puder desinstalar o MSI (máquina gerenciada, por exemplo), instale o rustup e ponha o
`.cargo\bin` na frente do PATH só na sessão em que for compilar:

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
rustc -vV | Select-String host    # tem que dar x86_64-pc-windows-gnu
cargo install --locked --path .
```

### 2.4 rustup na variante MSVC

Se o Visual Studio não tem o componente de C++, troque para o GNU (o rustup baixa o toolchain se
ainda não tiver):

```powershell
rustup default stable-x86_64-pc-windows-gnu
```

Se você tem o componente de C++ e prefere a variante MSVC, pode usar como está. Só compile pelo
PowerShell (veja a seção 3).

## 3. Baixar e instalar o agent-dash

### 3.1 Baixar o executável (recomendado)

Cada release traz o `agent-dash.exe` pronto, sem dependências, e **ele mesmo é o instalador**.

1. Baixe o `agent-dash.exe` do [release mais recente](https://github.com/Antonio-Ramon/agent-dash/releases/latest).
2. Dê dois cliques nele. Abre um terminal com uma única pergunta: onde instalar.
   Aperte Enter para aceitar a pasta padrão, `%LOCALAPPDATA%\Programs\agent-dash`, ou digite outra.
3. Ele se copia para essa pasta e a põe no PATH do seu usuário (não precisa de administrador).
   No fim, pergunta se você quer abrir o dashboard na hora.

```
agent-dash 0.6.0 — instalação

Onde instalar? (Enter para aceitar)
[C:\Users\voce\AppData\Local\Programs\agent-dash]:
  ✓ Instalado em C:\Users\voce\AppData\Local\Programs\agent-dash\agent-dash.exe
  ✓ Pasta adicionada ao PATH do usuário

Pronto! Abra um terminal novo e digite: agent-dash
```

- O arquivo baixado pode ser apagado depois: o que fica valendo é a cópia instalada.
- O PATH novo só vale nos terminais abertos depois. Abra um terminal novo antes de conferir (abaixo).
- Rodar o instalador de novo não duplica o PATH. Se já houver um agent-dash instalado, a pasta dele
  vem como padrão e o executável é trocado.
- O Windows pode mostrar o aviso do SmartScreen ("O Windows protegeu o computador") no arquivo
  baixado. Clique em **Mais informações > Executar assim mesmo**.
- Para abrir o arquivo baixado sem instalar, defina `AGENT_DASH_NO_INSTALL=1` antes de rodá-lo.
- Sem perguntas (scripts): `agent-dash.exe --install` instala na pasta padrão, e
  `agent-dash.exe --install D:\ferramentas\agent-dash` instala na pasta dada.

### 3.2 Compilar a partir do código

Precisa do Rust preparado (seção 2). Pelo **PowerShell**:

```powershell
git clone https://github.com/Antonio-Ramon/agent-dash.git
cd agent-dash
cargo install --locked --path .
```

- A compilação leva de 1 a 3 minutos na primeira vez.
- Evite o Git Bash para compilar: nele, o toolchain MSVC encontra o `link` do próprio Git (um
  utilitário de arquivos) no lugar do linker da Microsoft e falha com `link: extra operand`.
- O executável vai para `%USERPROFILE%\.cargo\bin\agent-dash.exe`, que o rustup já colocou no PATH.
- **O `--locked` é obrigatório.** Sem ele o cargo pega versões mais novas de algumas dependências e a compilação falha com `error calling dlltool` (veja "Problemas comuns").

Confira:

```powershell
agent-dash --help
agent-dash --dump     # resumo em texto das suas sessões, sem abrir a interface
```

### 3.3 Linux: `.deb`, `.rpm` ou Arch

Cada release traz pacotes para Linux x86_64. O binário é estático (musl): funciona em qualquer
distro, sem depender da versão da glibc. Baixe do [release mais recente](https://github.com/Antonio-Ramon/agent-dash/releases/latest)
o arquivo da sua distro e instale:

| Distro | Arquivo | Instalar | Desinstalar |
|---|---|---|---|
| Debian, Ubuntu, Mint, Pop!_OS | `agent-dash_X.Y.Z-1_amd64.deb` | `sudo apt install ./agent-dash_*_amd64.deb` | `sudo apt remove agent-dash` |
| Fedora, RHEL, Rocky, openSUSE | `agent-dash-X.Y.Z-1.x86_64.rpm` | `sudo dnf install ./agent-dash-*.x86_64.rpm` (openSUSE: `sudo zypper install ...`) | `sudo dnf remove agent-dash` |
| Arch, Manjaro, EndeavourOS | `PKGBUILD` | numa pasta vazia com o `PKGBUILD`: `makepkg -si` | `sudo pacman -R agent-dash-bin` |
| Qualquer outra | `agent-dash-x86_64-linux` | `install -Dm755 agent-dash-x86_64-linux ~/.local/bin/agent-dash` | `rm ~/.local/bin/agent-dash` |

- O executável vai para `/usr/bin/agent-dash` (já no PATH). Confira com `agent-dash --version`.
- O `PKGBUILD` baixa o binário do próprio release e confere o SHA-256 antes de instalar.
- **No Linux não há atualização automática**: quem cuida de `/usr/bin` é o gerenciador de pacotes.
  Para atualizar, baixe o pacote da versão nova e instale por cima, com o mesmo comando.

## 4. Primeiro uso

Abra um terminal (de preferência o Windows Terminal, com a janela grande) e rode:

```powershell
agent-dash
```

Na primeira abertura o cabeçalho mostra "lendo histórico N%" enquanto o histórico de tokens carrega em segundo plano. As sessões abertas aparecem na hora.

### A tela

```
 agent-dash  5 sessões (2 trabalhando) │ 0 agentes │ 0 shells 1 monitors │ hoje 145.9M tok ▂▃█
┏[1] Sessões ━━━━━━━━━━┓╭ Sessão … ─ Resumo  Atividade  Processos  Chat ─────────────╮
┃● minha-sessao  ocupada┃│                                                            │
┗━━━━━━━━━━━━━━━━━━━━━━┛│   painel principal: detalhes do item selecionado           │
╭[2] Agentes ──────────╮│   (ou o chat da sessão)                                    │
╭[3] Shells/Monitors ──╮│                                                            │
╭[4] Uso por dia ──────╮╰────────────────────────────────────────────────────────────╯
 1-4 painel  ↑↓ mover  [ ] aba  z zoom  …  ? ajuda  q sair
```

- **Esquerda**: quatro painéis. `1`, `2`, `3`, `4` (ou `Tab`) escolhem o painel; `↑` `↓` (ou `j` `k`) movem a seleção.
- **Direita**: detalhes do item selecionado. `[` e `]` trocam de aba.
- **Rodapé**: os atalhos que valem para o painel atual. `?` mostra todos.

### O que os símbolos querem dizer

| Símbolo | Significado |
|---|---|
| `●` amarelo | sessão ocupada / agente ou task rodando |
| `●` verde | sessão ociosa |
| `●` ciano | sessão rodando um comando de shell |
| `◐` | sessão em background parada, esperando uma resposta sua |
| `○` | sessão encerrada (aparece com `a`) |
| `◆` / `◇` | sessão de outro agente (Antigravity, Codex): mesmas cores do `●` / encerrada |
| `⚑n` / `⚙n` | agentes / tasks rodando naquela sessão |
| `✓` `✗` `◌` `?` | task concluída / interrompida ou com falha / monitor expirado / órfã |

## 5. Tarefas do dia a dia

### Acompanhar o consumo
- Painel `1`: CPU, RAM e % RAM de cada sessão (fatia da máquina inteira, processo da sessão + filhos) e os tokens dela; a aba **Resumo** detalha entrada, cache, saída e contexto atual.
  Vale também para as sessões do Antigravity (os tokens aparecem depois da primeira resposta).
- Painel `4`: tokens por dia; `↑` `↓` escolhem o dia e a direita mostra o consumo por modelo.
- Com mais de um agente (Claude e Antigravity), as barras ficam empilhadas com uma cor por agente,
  o cabeçalho mostra um número por agente e a tabela agrupa os modelos por agente.
- `v` alterna entre todos os agentes e um só (cabeçalho, barras, totais e tabela).

### Abrir uma instância nova
1. Aperte `n`.
2. Escolha o diretório: digite para filtrar os repositórios conhecidos ou digite o caminho de
   qualquer pasta. A lista mostra, nesta ordem, o caminho digitado (se a pasta existe), os
   repositórios conhecidos e as subpastas do disco que completam o caminho. `↑` `↓` escolhem;
   `→` com o cursor no fim do texto entra na pasta destacada e lista as subpastas dela.
   Caminho colado do Explorer, com aspas, e `~` (a pasta do usuário) funcionam.
3. `Tab` vai para os outros campos: agente (Claude, Antigravity, Codex), modelo, modo (**aqui no painel**, aba nova do terminal ou, só no Claude, background), nome e prompt inicial. `←` `→` trocam agente, modelo e modo.
4. `Enter` inicia.

Agente que não está instalado aparece riscado, com o comando para instalar embaixo. O Codex, por
exemplo, instala com `npm install -g @openai/codex`. Detalhes no [README](README.md#outros-agentes-antigravity-codex).

### Conversar dentro do dashboard
- `Enter` numa sessão entra no chat dela. Funciona para sessões abertas pelo dashboard, encerradas (são retomadas) e em background.
- `F12` devolve o teclado ao dashboard; o chat continua rodando. Para trocar de conversa: `F12`, escolha outra sessão, `Enter`.
- `Ctrl+Enter` quebra linha; `Shift+PgUp` / `Shift+PgDn` rolam o chat; `z` (fora do chat) deixa o painel em tela cheia.
- A linha embaixo do chat mostra o contexto atual e os tokens gastos pela sessão.
- Uma sessão que já está aberta em **outra aba do terminal** não pode ser trazida para dentro: encerre-a com `x` e dê `Enter` para retomá-la aqui.

### Parar e limpar
- `x` num shell ou monitor (painel `3`) para o processo. `x` numa sessão (painel `1`) encerra a sessão; a conversa fica salva.
- `d` tira da lista um item já terminado; `D` tira todos os terminados do painel; `u` desfaz.
- Tudo que mata processo pede confirmação (`y` / `n`).
- Subagentes e workflows não podem ser parados individualmente: eles rodam dentro do processo da sessão.

### Outros atalhos úteis
| Tecla | Ação |
|---|---|
| `a` | mostrar também o que já terminou nas últimas 24h |
| `f` | agentes e tasks só da sessão selecionada |
| `v` | uso de tokens: todos os agentes ou um só |
| `o` | sessão: abrir numa aba nova do terminal · task: abrir a saída no Bloco de Notas |
| `e` | abrir a pasta da sessão no Explorer |
| `c` | copiar (`claude --resume <id>`, id do agente, caminho da saída) |
| `r` | forçar atualização |
| `q` | sair (com chats abertos, pede confirmação: eles fecham junto) |

## 6. Atualizar

**No Windows, a partir da versão 0.2.0, o agent-dash se atualiza sozinho.** No Linux, atualize pelo pacote (seção 3.3). Ao abrir, ele confere o release mais
recente no GitHub; se houver versão mais nova, baixa o executável, troca o atual e reabre já
atualizado. Não precisa de Rust nem do repositório para isso.

- Sem internet (ou se o download falhar), ele abre na versão instalada, sem reclamar.
- `agent-dash --version` mostra a versão; ela também aparece no título da ajuda (`?`).
- `agent-dash --update` faz a mesma checagem sem abrir a interface.
- Para desligar a atualização automática, defina a variável de ambiente `AGENT_DASH_NO_UPDATE=1`.
- O executável anterior fica como `agent-dash.old.exe` ao lado do novo e é apagado na abertura seguinte.

Quem instalou uma versão anterior à 0.2.0 precisa atualizar à mão **uma última vez**. Feche o
`agent-dash` (o Windows não deixa substituir um executável em uso) e rode, na pasta do repositório:

```powershell
git pull
cargo install --locked --path .
```

Quem desenvolve: uma versão nova é publicada quando o `version` do `Cargo.toml` muda na `main`
(o workflow `release` compila e cria o release `vX.Y.Z`). Sem mudar o `version`, nada é publicado.

## 7. Desinstalar

```powershell
agent-dash --uninstall                                         # se instalou pelo executável (3.1)
cargo uninstall agent-dash                                     # se compilou (3.2)
Remove-Item -Recurse "$env:LOCALAPPDATA\agent-dash"            # lista de itens limpos com `d`
```

No Linux, use o comando de desinstalar da tabela da [3.3](#33-linux-deb-rpm-ou-arch).

`agent-dash --uninstall` tira a pasta de instalação do PATH do usuário e apaga o executável e a pasta.
Ele só mexe numa pasta que tenha apenas o agent-dash: se houver outros arquivos nela, avisa e não
mexe em nada.

O agent-dash só lê `~/.claude`; desinstalar não apaga nenhuma conversa.

## 8. Problemas comuns

| Sintoma | Causa e solução |
|---|---|
| `agent-dash` não é reconhecido como comando | Abra um terminal novo. Se continuar, confira se a pasta do executável está no PATH: `%LOCALAPPDATA%\Programs\agent-dash` (3.1) ou `%USERPROFILE%\.cargo\bin` (3.2). |
| `error calling dlltool 'dlltool.exe': program not found` ao compilar | Faltou o `--locked`. Rode `cargo install --locked --path .`. Não rode `cargo update`: ele desfaz as versões fixadas no `Cargo.lock`. |
| `error: linker 'link.exe' not found` ao compilar | Seu Rust está na variante MSVC sem o componente de C++ do Visual Studio. Rode `rustup default stable-x86_64-pc-windows-gnu` e instale de novo. Se `rustup` não for reconhecido, seu Rust veio do MSI: veja a [2.3](#23-rust-instalado-pelo-msi). |
| `link: extra operand '...rcgu.o'` ao compilar | Você compilou pelo Git Bash com o toolchain MSVC, e o `link` chamado foi o do Git. Mude para o toolchain GNU (seção 2) ou compile pelo PowerShell. |
| `rustup` não é reconhecido como comando | Ou o terminal é anterior à instalação (abra um novo), ou seu Rust veio do instalador MSI, que não traz rustup. Veja a [2.3](#23-rust-instalado-pelo-msi). |
| Instalei o rustup, mas o build falha igual | O `cargo` do MSI continua vindo antes no PATH. `where.exe cargo` mostra qual está sendo usado; veja a [2.3](#23-rust-instalado-pelo-msi). |
| "o dashboard precisa de um terminal interativo" | Você rodou com a saída redirecionada ou de dentro de outra ferramenta. Rode direto no terminal, ou use `agent-dash --dump`. |
| Símbolos aparecem como quadrados ou a tela fica desalinhada | Use o Windows Terminal com uma fonte como Cascadia Mono/Code. |
| Nenhuma sessão aparece | Confira se há um Claude Code aberto (`claude agents`). Se você usa `CLAUDE_CONFIG_DIR`, o agent-dash precisa da mesma variável. |
| "Workspace not trusted" ao iniciar em background | Abra `claude` uma vez naquela pasta e aceite o aviso de confiança; depois tente de novo. |
| `x` num shell responde "não dá para saber qual é com segurança" | Há mais de um processo que combina com aquela task. O dashboard prefere não arriscar o processo errado; pare pela própria sessão. |
| O chat parece lento logo depois de abrir | O Claude Code ainda está carregando plugins e MCPs; costuma normalizar em alguns segundos. |
