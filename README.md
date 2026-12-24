# Cold Vector

Jogo de batalha entre naves espaciais, em Rust. As naves têm inércia: para frear, é preciso virar e queimar o motor na direção oposta. Não existe barra de vida. Cada tiro atravessa a blindagem e atinge o que estiver no caminho, seja um reator, um tanque ou um tripulante.

Projeto pessoal, feito para jogar localmente. Não é publicado nem distribuído.

O universo, as naves, as bandeiras e os sons são originais e gerados por código. A inspiração é a ficção científica que leva a física a sério.

## Instalar e jogar

Precisa de Rust estável e de uma placa de vídeo com Vulkan. No Debian, também dos pacotes `libasound2-dev` e `libudev-dev`.

```bash
cargo build --release
./scripts/install.sh    # copia para ~/.local/bin e cria o atalho no menu de aplicativos
cold-vector
```

Para rodar sem instalar: `cargo run --release`. No Windows, o mesmo comando deve funcionar, mas ainda não foi testado.

## Controles

| Tecla | Ação |
| --- | --- |
| Mouse | olha em volta; a nave não gira junto |
| Botão direito | mira telescópica; a roda ajusta o zoom |
| Roda | aproxima ou afasta a câmera |
| `W` (segurar) | vira a nave para onde a câmera olha e acelera |
| `S` (segurar) | desliga o motor, vira ao contrário da câmera e acelera para trás |
| `Shift` `Ctrl` | mais potência, menos potência |
| `Shift` de novo | passa do limite de cruzeiro; a tripulação não aguenta muito tempo |
| `A` `D` `Espaço` `C` | propulsores laterais |
| `Q` `E` | rolar |
| `Z` | igualar a velocidade com a do alvo |
| `F` | manter o nariz na solução de tiro |
| `1` `2` `3` e clique | railgun, canhões de defesa no manual, torpedos |
| `G` (segurar) | lançar torpedos sem trocar de arma |
| `R` | canhões automáticos: defesa, fogo livre, cessar fogo |
| `V` | soltar iscas |
| `X` | cancelar a manobra automática |
| `T` `Tab` | próximo alvo, alvo mais perto da mira |
| `L` | abrir ou recolher os radiadores |
| `K` | pressurizar ou esvaziar a cabine |
| `B` | ejetar o reator em falha |
| `P` | piloto automático |
| `F1` `Esc` | ajuda, voltar ao menu |

## Primeira batalha

1. Aperte `F`. A nave passa a apontar para onde o alvo vai estar quando o tiro chegar (o círculo verde).
2. Segure o clique esquerdo para disparar a railgun assim que ela recarregar.
3. Segure `G` para lançar uma salva. Torpedos sozinhos são abatidos; vários ao mesmo tempo passam.
4. Quando aparecer o aviso de torpedos a caminho, solte iscas com `V` e saia da linha com `W` olhando para o lado.
5. Se estiver se aproximando rápido demais, `Z` vira a nave e freia.

O painel no canto inferior direito mostra cada acerto importante: a trajetória do tiro dentro da nave e o que ele quebrou.

## Batalha personalizada

No menu você escolhe a sua nave entre 12 classes, em qual lado cada nação luta (A, B ou C) e quantas naves de cada classe ela traz, até 16 no total. Nações no mesmo lado são aliadas. Também dá para escolher a habilidade das tripulações, a distância inicial e o local. Os botões Duelo, Esquadras e Três nações preenchem tudo de uma vez.

## Documentação

- [Mecânicas](docs/mechanics.md): dano, armas, calor, tripulação e números de balanceamento.
- [Arquitetura](docs/architecture.md): como o código se divide e onde mexer.
- [Decisões](docs/decisions.md): o que foi escolhido e por quê.
