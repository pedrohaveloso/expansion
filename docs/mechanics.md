# Mecânicas

Os números vivem no código. Esta página explica as regras e aponta onde cada valor está.

## Classes

Oito por nação, da menor para a maior.

| Pacto Meridiano | Porte | Papel |
| --- | --- | --- |
| Aurora, 46 m | leve | patrulha com escudo de proa |
| Equinócio, 66 m | leve | corveta de uso geral |
| Penumbra, 92 m | pesada | 8 tubos em dois blocos laterais |
| Crepúsculo, 94 m | pesada | canhoneira de casco duplo |
| Eclipse, 116 m | pesada | escolta: 14 canhões de defesa e muitas iscas |
| Solstício, 150 m | pesada | cruzador |
| Apogeu, 178 m | capital | 3 railguns fixas na proa |
| Zênite, 216 m | capital | couraçado |

| Diretório Vésper | Porte | Papel |
| --- | --- | --- |
| Agulha, 28 m | leve | batedor: a mais rápida e a mais frágil |
| Punhal, 38 m | leve | interceptador |
| Estilete, 60 m | leve | corveta |
| Sabre, 84 m | pesada | casco assimétrico, uma railgun fixa e uma em torre |
| Lança, 124 m | pesada | atiradora: uma railgun que recarrega em 2,8 s |
| Alabarda, 138 m | pesada | cruzador |
| Cimitarra, 158 m | pesada | três torres e quatro lâminas armadas |
| Montante, 188 m | capital | cruzador de batalha |

| Comuna dos Anéis | Porte | Papel |
| --- | --- | --- |
| Faísca, 35 m | leve | canhoneira de defesa de ponto |
| Cascalho, 41 m | leve | lancha de torpedos |
| Garimpeiro, 62 m | leve | mineradora armada |
| Marreta, 80 m | pesada | proa com a blindagem mais grossa do jogo |
| Enxame, 98 m | pesada | 12 tubos e 60 torpedos |
| Cabrestante, 150 m | pesada | navio de estaleiro com três torres |
| Monção, 156 m | pesada | cruzador de torpedos |
| Colmeia, 182 m | capital | nave-mãe |

Operações e campanha usam a linha principal de cada nação (`ShipClass::core`) nos papéis fixos. As outras classes aparecem nas patrulhas, nos portos e na batalha personalizada.

Uma batalha tem até três lados e termina quando sobra só um capaz de lutar.

## Voo

A nave guarda a velocidade que tem. O motor principal só empurra para a frente, então frear exige virar. Cada queima consome Δv, que não volta.

- Empuxo normal vai até o limite de cruzeiro da classe (1,7 a 8 g). Com a potência acima de 100%, vai até o limite estrutural (3,4 a 14,5 g).
- Acima de 4,5 g o esforço da tripulação sobe; abaixo, desce. Passando de 100%, pessoas se ferem e o motor é limitado a 2 g quando elas apagam.
- O motor só queima depois que o nariz chega à direção pedida: a nave corta, vira e então acelera.
- O giro respeita a tripulação: a ponta da nave puxa no máximo 5 g no giro sustentado e 3 g ao começar ou parar. Por isso uma nave de 28 m gira muito mais rápido que uma de 200 m. A agilidade de cada nação ajusta o valor (`turn_rate` e `turn_acceleration`, em `spec.rs`).
- Quem gira a nave são os propulsores de manobra. Eles disparam para começar a virada e de novo, do outro lado, para pará-la. Destruídos, a nave vira devagar.
- Os mesmos propulsores dão de 0,3 a 1,9 g de lado e servem para sair da linha de tiro.

Valores por classe: `src/sim/spec.rs`. Regras: `src/sim/ship.rs`.

### Assistência de voo

`src/sim/navigation.rs` transforma um pedido em rumo, potência e propulsores, dentro dos mesmos limites físicos de quem pilota na mão.

- `W`, com a assistência ligada em Configurações, leva a nave para onde a câmera olha e gasta parte do empuxo anulando a deriva. Com 100% de potência, a velocidade se estabiliza em 420 m/s; com 50%, em 210.
- `X` vira a popa para o movimento e queima até parar. A interface mostra a distância que falta.
- `E` e o mapa mandam a nave a um ponto. Ela acelera, vira na hora certa, freia e chega parada, desviando de asteroides. A viagem termina a 120 m do destino.

Parada e velocidade são medidas em relação ao campo de batalha. A assistência vem desligada: `W` é só motor para a frente, e a deriva continua. `X`, `E` e o mapa funcionam nos dois casos.

## Dano

Não há pontos de vida do casco. Cada projétil é um raio (`src/sim/damage.rs`):

1. A blindagem gasta penetração conforme a espessura e o ângulo. Tiro rasante de baixa penetração ricocheteia.
2. Dentro do casco, cada módulo no caminho recebe dano e freia o projétil.
3. Estilhaços saem em cone atrás da blindagem e dos módulos atingidos.
4. Tripulantes na trajetória principal morrem. Estilhaços ferem ou matam.
5. Se sobrar penetração, o projétil sai pelo outro lado.

### Onde o tiro mata

Não há limite de dano por tiro nem sorteio de morte súbita sem motivo. O que decide é por onde passa o projétil de railgun ou o jato de um torpedo:

- pelo núcleo do reator (24% centrais do volume): a nave explode na hora;
- pelo vaso de contenção em volta (até 46%): começa a falha de contenção, com 14 s para ejetar com `B`;
- pela borda do reator: dano comum;
- por um paiol carregado: a chance de detonar cresce com o caminho percorrido dentro dele e com a carga. Um paiol vazio não explode.

Projéteis de canhão e estilhaços não têm energia para isso; eles só danificam módulos aos poucos. Atirar de frente, através do escudo de proa, ou de lado, direto no reator, dá resultados bem diferentes.

Estados de um módulo: operante, danificado (65% do rendimento), crítico (30%) e destruído. Os externos (canhões, radiadores, sensores, propulsores, motor) não têm conserto depois de destruídos. Os internos voltam até um estado precário se houver engenheiros vivos.

| Módulo perdido | Consequência |
| --- | --- |
| Reator | por desgaste, 60% de chance de falha de contenção: 14 s para ejetar com `B` ou a nave explode. Sem reator, restam 150 s de bateria, sem motor principal nem railgun |
| Paiol | perde os torpedos guardados; quanto mais cheio, maior a chance de explodir a nave |
| Tanque | vaza Δv |
| Ponte | sem leme até outro tripulante assumir |
| Sensores | canhões e railgun perdem precisão |
| Radiadores | o calor acumula |
| Controle de avarias | reparos e combate a incêndio mais lentos |

Uma nave sai de combate quando explode, quando fica sem tripulação ou quando perde motor, railguns e torpedos.

## Início da batalha

As railguns e os torpedos de todos ficam travados por 12 s, e reforços chegam com 6 s de trava. Os canhões de defesa funcionam desde o começo. A tripulação inimiga ainda erra mais nos primeiros 40 s, enquanto acerta a solução de tiro.

## Destruição

Quando a nave explode, o casco é cortado em 9 a 26 pedaços irregulares, com conveses, vigas e máquinas à mostra. Os pedaços partem do módulo que falhou: uma explosão de reator espalha a popa, e um paiol na proa arranca a frente. Isso é só visual e não muda a simulação.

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
| Munição | 16 a 180 | 1.200 a 3.800 por torre | 2 a 60 |
| Uso | qualquer distância; quanto mais longe, mais fácil de desviar | torpedos, e naves a até 4,2 km | salvas |

- As naves leves, a Lança e o Apogeu têm railguns fixas na proa, e a nave se vira para atirar. As outras têm torres.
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
| Aurora | 0 | 0,9 | 4,8 | 12,1 |
| Equinócio | 0 | 0,4 | 2,8 | 9,6 |
| Penumbra | 0 | 0,1 | 1,4 | 8,8 |
| Crepúsculo | 0 | 0,4 | 1,2 | 7,4 |
| Eclipse | 0 | 0 | 0 | 1,8 |
| Solstício | 0 | 0 | 1,2 | 7,8 |
| Apogeu | 0 | 0 | 1,2 | 8 |
| Zênite | 0 | 0 | 0,6 | 5 |
| Agulha | 1,4 | 3 | 7,4 | 15,1 |
| Punhal | 1 | 2,8 | 6,8 | 14,6 |
| Estilete | 0 | 0,9 | 4,4 | 11,9 |
| Sabre | 0 | 0,2 | 2,6 | 9,6 |
| Lança | 0,4 | 2 | 5,6 | 12,5 |
| Alabarda | 0 | 0,1 | 1,2 | 9,4 |
| Cimitarra | 0 | 0,1 | 1,8 | 8 |
| Montante | 0 | 0 | 0,5 | 5,6 |
| Faísca | 0 | 0,8 | 3,9 | 12 |
| Cascalho | 1,2 | 2,6 | 6,9 | 15,1 |
| Garimpeiro | 0 | 0,8 | 4,9 | 12,2 |
| Marreta | 0 | 0,4 | 2 | 7,4 |
| Enxame | 0 | 0,5 | 3,4 | 11 |
| Cabrestante | 0 | 0 | 1,6 | 5,2 |
| Monção | 0 | 0 | 1,1 | 8 |
| Colmeia | 0 | 0,1 | 1,8 | 8,8 |

Para medir de novo:

```bash
cargo test --lib leakage_report -- --ignored --nocapture      # defesa de ponto
cargo test --lib balance_report -- --ignored --nocapture      # duelos entre classes
cargo test --lib operations_report -- --ignored --nocapture   # vitórias por operação
cargo test --lib campaign_report -- --ignored --nocapture     # campanhas inteiras
```

Nos relatórios, quem joga é o piloto automático. Em 2026-12-25 ele vencia as operações entre 0% e 100% das vezes, conforme a nave, e não terminou nenhuma de 30 campanhas, chegando em geral aos setores 2 e 3. Uma pessoa deve ir melhor, porque ele não planeja a rota nem as compras e foge do bloqueio quando perde as armas.

Nos duelos entre classes do mesmo porte, a maioria vence entre 40% e 65%. Aurora (70%) ganha fácil de naves leves por causa do escudo, e Agulha, Alabarda e Montante (perto de 30%) sofrem de perto: elas dependem de distância e manobra, que o piloto automático explora pouco. Uma batalha dura em média 106 s, e 0,4 nave explode em cada uma.
