# Cold Vector

Jogo de batalha entre naves com física newtoniana e dano por módulo e tripulante. Rust, Bevy 0.20, Vulkan. Uso pessoal e local: não é publicado (`publish = false`).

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
```

`cargo test` não recompila o binário: rode `cargo build` antes de conferir algo na tela.

Para ver o jogo sem jogar, as opções abaixo abrem a janela, salvam capturas e fecham:

```bash
cargo run -- --demo --ship 5 --preset 2 --distance 7000 --shot /caminho/a.png 5 --burst 10
```

`--ship` é a posição em `ShipClass::ALL`, `--preset` é 0 duelo, 1 esquadras ou 2 três nações, `--demo` põe o computador em todas as naves, `--shot` recebe arquivo e segundos de espera, e `--burst` salva várias imagens com 2 s de intervalo. O usuário pode estar usando o computador: não envie teclado nem mouse sintéticos para testar. Os controles têm testes em `view/camera.rs`, e o modo `--demo` não depende de foco. Mudança visual só está pronta depois de olhar as capturas.

## Código

- `src/sim/` é a simulação: Rust puro, sem ECS, determinística por semente, passo fixo de 1/60 s, `f64`. Do Bevy usa só os tipos de matemática. Nada de renderização, tempo real ou entrada aqui.
- `src/view/` lê a simulação e desenha. Nunca altera o estado da batalha, exceto pelos `Controls` da nave do jogador.
- Não existe barra de vida. Uma nave só perde capacidade quando um módulo quebra ou alguém se fere. Não introduza pontos de vida do casco.
- O computador do inimigo obedece às mesmas regras do jogador: mesma munição, mesmo Δv, mesmos limites de aceleração.
- Mudou um número de combate? Rode os relatórios de balanceamento antes e depois.
- Interface em português; código, identificadores e commits em inglês.
