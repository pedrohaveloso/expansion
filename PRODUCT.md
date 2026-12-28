# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Stack

O valor acima é só o mais próximo que a skill reconhece. O Expansion é um jogo de computador para Windows e Linux, em Rust com Bevy 0.20 e Vulkan. A interface é desenhada pelo próprio jogo com nós de `bevy::ui`: não há HTML, CSS nem navegador. O detector da impeccable só lê HTML e CSS, então a conferência é feita sobre capturas (`docs/architecture.md`, "Ver sem jogar").

## Users

Quem gosta de combate espacial com física levada a sério. Dois públicos têm o mesmo peso:

- quem abre o jogo pela primeira vez e precisa chegar à primeira batalha sem ler manual;
- quem já joga e quer comparar naves, armas e alcances com números.

A regra que atende aos dois: resumo visual primeiro, ficha completa logo abaixo, na mesma tela.

Joga-se com teclado e mouse, em tela cheia, por sessões longas, quase sempre sobre o preto do espaço. A referência de desempenho é uma GTX 1050 de 2 GB.

## Purpose

Comandar uma nave de guerra em que cada tiro tem consequência física. O tiro atravessa a blindagem e atinge o que estiver no caminho: um reator, um tanque, uma pessoa. Não existe barra de vida, e a interface nunca pode sugerir uma. O jogador lê módulos, tripulação, calor e Δv.

## Capabilities

- Instrução, Carreira, Naves, Campanha, Operações, Sobrevivência, Batalha livre e Com amigos.
- 132 naves de três nações, cada uma com modelo próprio, bandeira, pintura e lista de munição.
- Batalha com esquadra, esquadrilhas de porta-naves, quadro de avarias, mapa em 3D, luneta, planta do alvo com o caminho de cada tiro, radar e relatório.

## Constraints

- Universo original: nada de arte, nomes ou desenhos de séries, livros ou outros jogos.
- Interface em português. Números com vírgula decimal e sinal de menos verdadeiro.
- Em batalha, nada cobre a nave do jogador (centro e centro inferior da tela).
- Tudo é embutido no executável, sem arquivos ao lado. Fontes, imagens e sons de outras pessoas precisam de licença compatível com a GPL 3.0 ou posterior e de crédito em um `LICENSE.txt` na mesma pasta.
- As telas são desenhadas para 1920 × 1080. O tamanho da interface vai de 70% a 160%, mas para no maior valor em que nada se sobrepõe, e encolhe sozinho em telas menores.
- Os nomes do que está na tela da batalha aparecem ao segurar `Alt` e durante as lições.
- Cor nunca é o único sinal de estado: há sempre uma palavra, um número ou uma forma junto.
- Nada redundante: um dado aparece uma vez por tela, e título ou botão não ganha frase que o repita. Texto só fica se mudar o que quem joga vai fazer.

## Voice

Direta e concreta, na língua de quem está a bordo. Controles dizem o que fazem ("Iniciar operação"). Avisos dizem o problema e a saída ("Calor no limite: abra os radiadores L").

## Open decisions

- Suporte a controle (gamepad) e navegação completa dos menus por teclado.
- Outros idiomas.
