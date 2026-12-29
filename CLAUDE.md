# Expansion

Jogo de batalha entre naves com física newtoniana e dano por módulo e tripulação. Rust, Bevy 0.20, Vulkan. O código fica em `pedrohaveloso/expansion` e o jogo compilado em `pedrohaveloso/expansion-releases`, os dois públicos.

## Regra de manutenção

Este arquivo e `docs/` acompanham o código. Toda tarefa que muda uma mecânica, a arquitetura, um comando ou uma decisão atualiza o documento correspondente no mesmo trabalho:

- aparência, texto de tela ou componente da interface: `DESIGN.md`, e `PRODUCT.md` se mudar o público ou uma restrição;
- decisão nova ou revista: acrescente uma entrada em `docs/decisions.md`, com data e motivo;
- regra de combate, arma, nave ou número de balanceamento: `docs/mechanics.md`;
- módulo, fluxo de dados ou formato: `docs/architecture.md`;
- proteção contra dados de fora (rede, atualização, salvamentos): `docs/security.md`;
- mudança que quem joga percebe: uma linha em "Não publicado", no `CHANGELOG.md`, escrita para quem joga;
- comando, convenção ou limite que vale para qualquer tarefa: este arquivo.

Se um documento contradiz o código, corrija o documento e diga isso no resumo da tarefa.

## Identidade

O universo é original: facções, bandeiras, naves, nomes, sons e interface são deste projeto. Não copie arte, nomes nem desenhos de séries, livros ou outros jogos. Referências servem para entender mecânicas.

## Comandos

```bash
cargo run --release                     # joga
cargo test --lib                        # testes
cargo clippy --all-targets -- -D warnings
cargo fmt
cargo deny check                        # licenças e avisos de segurança
./scripts/install.sh                    # instala em ~/.local/bin com atalho no menu
./scripts/windows.sh                    # gera dist/Expansion.exe (precisa de cargo-xwin)
./scripts/balance.sh 0.4.0              # mede o equilíbrio e grava docs/balance/0.4.0.txt
./scripts/check-release.sh 0.4.0        # diz o que falta para publicar, sem mudar nada
./scripts/publish.sh 0.4.0              # testa, compila, assina e publica para todos os jogadores
```

Publicar chega ao computador de outras pessoas na hora: só com pedido explícito. Nunca use `--same-protocol` sem conferir que as duas versões ainda jogam juntas. A chave que assina fica em `~/.config/expansion/release.key`, fora do repositório. Nunca a mostre, copie para o projeto nem gere outra: sem ela, os jogos instalados recusam as próximas versões.

O repositório é público. Antes de um commit, confira se não entrou arquivo gerado, dump de memória, caminho pessoal ou credencial.

`cargo test` não recompila o binário: rode `cargo build` antes de conferir algo na tela.

Para ver o jogo sem jogar, use as opções de `docs/architecture.md`, em "Ver sem jogar", sempre com `XDG_DATA_HOME` apontando para uma pasta temporária, para não mexer nos salvamentos de quem usa o computador. Faça uma captura por vez: em paralelo, os modelos demoram a carregar e a imagem sai vazia.

O computador pode estar em uso: não envie teclado nem mouse sintéticos para testar. Os controles têm testes em `view/camera.rs`, e as transições são cobertas por `--tour`. Mudança visual só está pronta depois de olhar as capturas. Uma medida de desempenho só vale se as naves aparecem na imagem.

## Código

- `src/sim/` é a simulação: Rust puro, sem ECS, determinística por semente, passo fixo de 1/60 s, `f64`. Do Bevy usa só os tipos de matemática e, em `share.rs`, o grupo de threads. Nada de renderização, tempo real ou entrada aqui.
- `src/net/` são as partidas pela rede. Mudou uma mensagem, uma nave ou uma regra de combate? Aumente `PROTOCOL` em `net/wire.rs`: os dois lados montam a batalha por conta própria.
- Um campo novo em `Ship` que muda durante a batalha precisa entrar em `Condition` ou `Motion` (`sim/replica.rs`), ou os convidados não o veem.
- `src/career.rs` são as regras da carreira, e `src/lineage.rs`, o tabuleiro de cada nação. Um campo novo no salvamento precisa de valor padrão.
- Toda nave tem modelo próprio, feito para o papel e a nação dela. Não estique nem recolora um casco existente para criar outro. Depois de modelar, olhe: `GALLERY=venus:2 cargo test --lib gallery -- --ignored`. Mudou a forma de uma nave ou arma? Refaça os suportes, `cargo test --lib pack_moorings -- --ignored`, e depois os cartões, `cargo test --lib pack_portraits -- --ignored`.
- Nenhuma arma pode atirar através da própria nave. O teste `no_gun_shoots_through_its_own_ship` diz qual, onde e por quê.
- `src/campaign.rs` são as regras da campanha, também sem tela. Mudou o formato salvo ou os módulos de uma classe? Aumente `VERSION`.
- Online, `Battle` do convidado é uma cópia (`is_replica`): não decida nada a partir dela, e lembre que nosso time pode não ser o 0.
- Quem joga já tem progresso salvo, e a atualização é obrigatória. Antes de mudar um tipo salvo ou o identificador de uma classe de nave, leia "Salvamento" em `docs/architecture.md`. Nunca edite `tests/saves` de uma versão publicada para um teste passar.
- Todo dado que vem da rede é conferido antes de ser usado. Mexeu em uma proteção de `docs/security.md` ou criou uma entrada nova? O teste tenta a violação, tem um caso legítimo ao lado e falha quando a proteção é retirada. Atualize a tabela no mesmo trabalho.
- `src/view/` lê a simulação e desenha. Só altera a batalha pelos `Controls` da nave do jogador, pelas ordens à esquadra e ao encerrar uma batalha.
- Quem decide se um tiro mata é o lugar atingido (`pierce` em `damage.rs`). Não limite o dano por tiro para poupar o jogador.
- Não existe barra de vida. Uma nave só perde capacidade quando um módulo quebra ou alguém se fere. Não introduza pontos de vida do casco.
- O computador do inimigo obedece às mesmas regras do jogador: mesma munição, mesmo Δv, mesmos limites de aceleração.
- Mudou um número de combate? Rode `scripts/balance.sh` e compare com o arquivo da versão anterior em `docs/balance`.
- Para criar ou refazer uma tela, use a skill `impeccable`, com `PRODUCT.md` e `DESIGN.md`. O detector dela não lê Rust: confira pelas capturas (`--album`).
- Nas telas, cada dado aparece uma vez, nenhum texto repete outro, e imagem ou pictograma vem antes de palavra. Tintas, letras e botões vêm de `view/ui.rs`.
- Toda arma tem modelo próprio em `view/hulls/arsenal.rs`, usado na batalha e na interface.
- Interface em português; código, identificadores e commits em inglês.
