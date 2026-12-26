# Expansion

Jogo de batalha entre naves com física newtoniana e dano por módulo e tripulante. Rust, Bevy 0.20, Vulkan. Projeto pessoal, com o código em `pedrohaveloso/expansion` e o jogo compilado em `pedrohaveloso/expansion-releases`, os dois públicos.

## Regra de manutenção

Este arquivo e `docs/` acompanham o código. Toda tarefa que muda uma mecânica, a arquitetura, um comando ou uma decisão atualiza o documento correspondente no mesmo trabalho:

- decisão nova ou revista: acrescente uma entrada em `docs/decisions.md`, com data e motivo;
- regra de combate, arma, nave ou número de balanceamento: `docs/mechanics.md`;
- módulo, fluxo de dados ou formato: `docs/architecture.md`;
- comando, convenção ou limite que o Claude precise saber sempre: este arquivo.

Se um documento contradiz o código, corrija o documento e diga isso no resumo da tarefa.

## Identidade

O universo é original: facções, bandeiras, naves, nomes, sons e interface são deste projeto. Não copie arte, nomes nem desenhos de séries, livros ou outros jogos. Referências servem para entender mecânicas.

## Comandos

```bash
cargo run --release                     # joga
cargo test --lib                        # testes
cargo test --release --lib -- --ignored --nocapture   # relatórios de balanceamento
cargo clippy --all-targets -- -D warnings
cargo fmt
cargo deny check                        # licenças e avisos de segurança
./scripts/install.sh                    # instala em ~/.local/bin com atalho no menu
./scripts/windows.sh                    # gera dist/Expansion.exe (precisa de cargo-xwin)
./scripts/publish.sh 0.3.0              # testa, compila, assina e publica para todos os jogadores
```

Publicar chega ao computador de outras pessoas na hora: só com pedido do usuário. A chave que assina fica em `~/.config/expansion/release.key`, fora do repositório. Nunca a mostre, copie para o projeto nem gere outra: sem ela, os jogos instalados recusam as próximas versões.

O repositório é público. Antes de um commit, confira se não entrou arquivo gerado, dump de memória, caminho pessoal ou credencial.

`cargo test` não recompila o binário: rode `cargo build` antes de conferir algo na tela.

Para ver o jogo sem jogar, use uma pasta de dados separada, para não mexer nos salvamentos do usuário:

```bash
export XDG_DATA_HOME=/caminho/temporario
cargo run -- --tour                                   # percorre todas as telas e modos e fecha
cargo run -- --page 3 --shot /caminho/a.png 4         # captura uma página do menu
cargo run -- --demo --mode 2 --rate 4 --shot /caminho/b.png 8 --burst 6
```

| Opção | Efeito |
| --- | --- |
| `--demo` | o computador pilota todas as naves |
| `--mode` | 0 personalizada, 1 a 8 operações, 20 sobrevivência, 21 carreira, 30 a 34 lições |
| `--place` | posição em `Place::ALL` |
| `--ship` | posição em `ShipClass::ALL` |
| `--preset` | na personalizada: 0 duelo, 1 esquadras, 2 três nações |
| `--distance` | metros entre os lados |
| `--rate` | velocidade do tempo |
| `--page` | página do menu, de 0 (início) a 9 (árvore); 7 é jogar com amigos e 8, carreira |
| `--shot` | arquivo e segundos de espera |
| `--burst` | número de capturas, com 2 s de intervalo |
| `--doom` | explode a nave do jogador depois desse tempo de batalha, em segundos |
| `--chart` | abre o mapa tático |
| `--host` | abre uma sala e escreve o código no log; com `--demo`, inicia quando alguém entra |
| `--guests` | com `--host --demo`, quantas pessoas esperar |
| `--join` | entra na sala do código |

Faça uma captura por vez: em paralelo, os modelos demoram a carregar e a imagem sai vazia.

O usuário pode estar usando o computador: não envie teclado nem mouse sintéticos para testar. Os controles têm testes em `view/camera.rs`, e as transições são cobertas por `--tour`. Mudança visual só está pronta depois de olhar as capturas.

## Código

- `src/sim/` é a simulação: Rust puro, sem ECS, determinística por semente, passo fixo de 1/60 s, `f64`. Do Bevy usa só os tipos de matemática. Nada de renderização, tempo real ou entrada aqui.
- `src/net/` são as partidas pela rede. Mudou uma mensagem, uma nave ou uma regra de combate? Aumente `PROTOCOL` em `net/wire.rs`: os dois lados montam a batalha por conta própria.
- Um campo novo em `Ship` que muda durante a batalha precisa entrar em `Condition` ou `Motion` (`sim/replica.rs`), ou os convidados não o veem.
- `src/career.rs` são as regras da carreira e o desenho das árvores. Um campo novo no salvamento precisa de valor padrão: os amigos já têm progresso salvo.
- Toda nave tem modelo próprio, feito para o papel e a nação dela. Não estique nem recolora um casco existente para criar outro. Depois de modelar, olhe: `GALLERY=venus:2 cargo test --lib gallery -- --ignored`.
- Nenhuma arma pode atirar através da própria nave. O teste `no_gun_shoots_through_its_own_ship` diz qual, onde e por quê.
- `src/campaign.rs` são as regras da campanha, também sem tela. Mudou o formato salvo ou os módulos de uma classe? Aumente `VERSION`.
- Online, `Battle` do convidado é uma cópia (`is_replica`): não decida nada a partir dela, e lembre que nosso time pode não ser o 0.
- `src/view/` lê a simulação e desenha. Só altera a batalha pelos `Controls` da nave do jogador, pelas ordens à esquadra e ao encerrar uma batalha.
- Quem decide se um tiro mata é o lugar atingido (`pierce` em `damage.rs`). Não limite o dano por tiro para poupar o jogador.
- Não existe barra de vida. Uma nave só perde capacidade quando um módulo quebra ou alguém se fere. Não introduza pontos de vida do casco.
- O computador do inimigo obedece às mesmas regras do jogador: mesma munição, mesmo Δv, mesmos limites de aceleração.
- Mudou um número de combate? Rode os relatórios de balanceamento antes e depois.
- Interface em português; código, identificadores e commits em inglês.
