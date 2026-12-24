# Mecânicas

Os números vivem no código. Esta página explica as regras e aponta onde cada valor está.

## Voo

A nave guarda a velocidade que tem. O motor principal só empurra para a frente, então frear exige virar. Cada queima consome Δv, que não volta.

- Empuxo normal vai até o limite de cruzeiro da classe (2,4 a 5 g). `Shift` passa disso, até o limite estrutural (5 a 10 g).
- Acima de 4,5 g o esforço da tripulação sobe; abaixo, desce. Passando de 100%, pessoas se ferem e o motor é limitado a 2 g quando elas apagam.
- Propulsores laterais dão de 0,4 a 1,1 g em qualquer direção e servem para sair da linha de tiro.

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
| Munição | 30 a 100 | 1.900 a 3.000 por torre | 6 a 36 |
| Uso | qualquer distância; quanto mais longe, mais fácil de desviar | torpedos, e naves a até 4,2 km | salvas |

- As naves leves têm a railgun fixa na proa: é preciso apontar a nave. As pesadas têm torres.
- O torpedo usa navegação proporcional, serpenteia na aproximação final e aguenta 3 acertos de canhão; o quarto o destrói.
- Iscas têm 42% de chance de desviar cada torpedo a menos de 12 km.

## Balanceamento

Referência da defesa de ponto, em torpedos que passam por salva (média de 8 simulações com a nave parada, medida em 2026-12-25):

| Classe | 2 | 4 | 8 | 16 |
| --- | --- | --- | --- | --- |
| Equinócio | 0 | 0,4 | 2,8 | 9,6 |
| Solstício | 0 | 0 | 1,2 | 7,8 |
| Estilete | 0 | 0,9 | 4,4 | 11,9 |
| Alabarda | 0 | 0,1 | 1,2 | 8,6 |
| Garimpeiro | 0 | 0,8 | 4,9 | 12,2 |
| Monção | 0 | 0 | 1,1 | 8,1 |

Para medir de novo:

```bash
cargo test --lib -- --ignored --nocapture
```
