# Mecânicas

Os números vivem no código. Esta página explica as regras e aponta onde cada valor está.

## Classes

| Facção | Leve | Pesada | Capital |
| --- | --- | --- | --- |
| Pacto Meridiano | Equinócio, 66 m | Crepúsculo, 94 m; Solstício, 150 m | Zênite, 216 m |
| Diretório Vésper | Punhal, 38 m; Estilete, 60 m | Alabarda, 138 m | Montante, 188 m |
| Comuna dos Anéis | Cascalho, 41 m; Garimpeiro, 62 m | Monção, 156 m | Colmeia, 182 m |

Uma batalha tem até três lados e termina quando sobra só um capaz de lutar.

## Voo

A nave guarda a velocidade que tem. O motor principal só empurra para a frente, então frear exige virar. Cada queima consome Δv, que não volta.

- Empuxo normal vai até o limite de cruzeiro da classe (1,7 a 7 g). Com a potência acima de 100%, vai até o limite estrutural (3,4 a 13 g).
- Acima de 4,5 g o esforço da tripulação sobe; abaixo, desce. Passando de 100%, pessoas se ferem e o motor é limitado a 2 g quando elas apagam.
- O motor só queima depois que o nariz chega à direção pedida: a nave corta, vira e então acelera.
- Quem gira a nave são os propulsores de manobra. Eles disparam para começar a virada e de novo, do outro lado, para pará-la. Destruídos, a nave vira devagar.
- Os mesmos propulsores dão de 0,3 a 1,6 g de lado e servem para sair da linha de tiro.

Valores por classe: `src/sim/spec.rs`. Regras: `src/sim/ship.rs`.

## Dano

Não há pontos de vida do casco. Cada projétil é um raio (`src/sim/damage.rs`):

1. A blindagem gasta penetração conforme a espessura e o ângulo. Tiro rasante de baixa penetração ricocheteia.
2. Dentro do casco, cada módulo no caminho recebe dano e freia o projétil.
3. Estilhaços saem em cone atrás da blindagem e dos módulos atingidos.
4. Tripulantes na trajetória principal morrem. Estilhaços ferem ou matam.
5. Se sobrar penetração, o projétil sai pelo outro lado.

Estados de um módulo: operante, danificado (65% do rendimento), crítico (30%) e destruído. Os externos (canhões, radiadores, sensores, propulsores, motor) não têm conserto depois de destruídos. Os internos voltam até um estado precário se houver engenheiros vivos.

| Módulo perdido | Consequência |
| --- | --- |
| Reator | 60% de chance de falha de contenção: 14 s para ejetar com `B` ou a nave explode. Sem reator, restam 150 s de bateria, sem motor principal nem railgun |
| Paiol | perde os torpedos guardados; quanto mais cheio, maior a chance de explodir a nave |
| Tanque | vaza Δv |
| Ponte | sem leme até outro tripulante assumir |
| Sensores | canhões e railgun perdem precisão |
| Radiadores | o calor acumula |
| Controle de avarias | reparos e combate a incêndio mais lentos |

Uma nave sai de combate quando explode, quando fica sem tripulação ou quando perde motor, railguns e torpedos.

## Tripulação

Cada pessoa tem função e posto: piloto, artilheiro, engenheiro e operador de sensores. Artilheiros afetam recarga e precisão, engenheiros consertam e apagam fogo. Se os pilotos morrem, outro tripulante assume depois de 7 s.

A cabine começa em vácuo, com a tripulação de traje: nada pega fogo. Pressurizar com `K` acelera os reparos, mas abre a porta para incêndios.

## Calor

Reator, motor e railgun geram calor, e só os radiadores o jogam fora. Abertos, eles podem ser atingidos. Recolhidos com `L`, ficam protegidos e a nave esquenta. Acima de 100%, o reator corta a potência pela metade e começa a se danificar.

## Armas

| | Railgun | Canhão de defesa | Torpedo |
| --- | --- | --- | --- |
| Velocidade | 14 km/s | 2,4 km/s | aproxima até 1,9 km/s, com 26 g |
| Penetração | 950 mm | 62 mm | 520 mm, mais 26 estilhaços |
| Munição | 18 a 180 | 1.500 a 3.600 por torre | 4 a 56 |
| Uso | qualquer distância; quanto mais longe, mais fácil de desviar | torpedos, e naves a até 4,2 km | salvas |

- As naves leves têm a railgun fixa na proa, e a nave se vira sozinha para atirar. As maiores têm torres.
- O torpedo usa navegação proporcional, serpenteia na aproximação final e aguenta 3 acertos de canhão; o quarto o destrói.
- Iscas têm 42% de chance de desviar cada torpedo a menos de 12 km.

## Terreno e colisões

Asteroides param tiros, torpedos e canhões, então servem de cobertura (`src/sim/field.rs`). Torpedos e capitães automáticos contornam as rochas. Bater a menos de 6 m/s só arranha; acima de 260 m/s a nave se parte.

## Recuar

Uma nave em retirada escapa quando fica a 22 km de todos os inimigos. Capitães automáticos recuam quando perdem as armas ou mais de dois terços da tripulação, exceto quem defende uma estação.

## Mira e reparos

`H` escolhe o sistema visado: motor, reator, railgun ou paiol. Tripulações com habilidade a partir de 45% também escolhem.

`N` define o que os engenheiros consertam primeiro. Um módulo por vez recebe todo o esforço.

## Campanha

As regras ficam em `src/campaign.rs`, sem nada de tela.

- Quatro setores, cada um com cinco colunas de paradas e um bloqueio no fim.
- Cada viagem aumenta a perseguição em 1. Em 6, a próxima batalha fica mais dura; vencer zera a conta.
- Entre paradas, a tripulação recupera 12% de cada sistema não destruído, um pouco de munição e um ferido.
- Nave que não pode voar é rebocada se a batalha foi vencida e perdida se não foi.
- Batalhas sobrevividas melhoram a pontaria em até 25%.
- Fechar o jogo no meio de uma batalha conta como retirada às pressas.

## Balanceamento

Referência da defesa de ponto, em torpedos que passam por salva (média de 8 simulações com a nave parada, medida em 2026-12-25):

| Classe | 2 | 4 | 8 | 16 |
| --- | --- | --- | --- | --- |
| Equinócio | 0 | 0,4 | 2,8 | 9,6 |
| Crepúsculo | 0 | 0,4 | 1,2 | 7,2 |
| Solstício | 0 | 0 | 1,2 | 7,8 |
| Zênite | 0 | 0 | 0,6 | 5 |
| Punhal | 1 | 2,8 | 6,8 | 14,6 |
| Estilete | 0 | 0,9 | 4,4 | 11,9 |
| Alabarda | 0 | 0,1 | 1,2 | 8,6 |
| Montante | 0 | 0 | 0,5 | 5,6 |
| Cascalho | 1,2 | 2,6 | 6,9 | 15,1 |
| Garimpeiro | 0 | 0,8 | 4,9 | 12,2 |
| Monção | 0 | 0 | 1,1 | 8,1 |
| Colmeia | 0 | 0,1 | 1,8 | 8,6 |

Para medir de novo:

```bash
cargo test --lib leakage_report -- --ignored --nocapture      # defesa de ponto
cargo test --lib balance_report -- --ignored --nocapture      # duelos entre classes
cargo test --lib operations_report -- --ignored --nocapture   # vitórias por operação
cargo test --lib campaign_report -- --ignored --nocapture     # campanhas inteiras
```

Nos relatórios, quem joga é o piloto automático. Em 2026-12-25 ele vencia as operações entre 10% e 100% das vezes, conforme a nave, e terminou 1 campanha em 30, chegando em geral aos setores 2 e 3. Uma pessoa deve ir melhor, porque ele não planeja a rota nem as compras.
