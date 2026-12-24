# Arquitetura

```text
src/
  main.rs        opções de linha de comando
  sim/           simulação, sem renderização
    mod.rs       Battle: passo fixo, colisões, eventos, vitória
    spec.rs      facções, classes e posição de cada módulo
    ship.rs      voo, energia, calor, tripulação, reparos
    damage.rs    trajeto de um projétil dentro da nave
    ordnance.rs  canhões, railguns, torpedos, iscas
    ai.rs        comandante automático
    math.rs      interceptação, geometria, números aleatórios
  view/          tudo que aparece ou faz som
    game.rs      ponte entre a simulação e a tela
    camera.rs    câmeras, teclado e mouse
    ships.rs     entidades das naves e torpedos
    fx.rs        traçantes, faíscas, gás, explosões
    hud.rs       interface de batalha
    hitcam.rs    câmera de impacto em raio-X
    menu.rs      menu e troca de telas
    audio.rs     sons sintetizados
    world.rs     materiais, sol, estrelas, planetas
    hulls.rs     modelos das naves
    meshes.rs    construtor de malhas, oclusão, traçado de raios
    textures.rs  texturas, bandeiras, planetas
    glow.wesl    shader de pluma, atmosfera e holograma
```

## Fluxo de um quadro

1. `camera.rs` lê a entrada e escreve os `Controls` da nave do jogador.
2. `step_battle` avança a simulação em passos de 1/60 s e recolhe os eventos.
3. HUD, efeitos, sons e câmera de impacto reagem aos eventos e leem o estado.
4. As posições são interpoladas entre os dois últimos passos e convertidas para `f32` em relação à nave do jogador.

A simulação não conhece a tela. O mesmo `Battle` roda em testes sem janela.

## Coordenadas

No espaço da nave, a proa aponta para -Z, a popa para +Z e o dorso para +Y, em metros. `spec.rs` descreve volumes de casco e módulos nesse espaço, e `hulls.rs` modela por cima dos mesmos números. Ao mover um módulo, confira os dois: os testes de `hulls.rs` acusam torres soltas e cascos sem volume.

## Renderização

- Três câmeras: principal, telescópio do alvo e câmera de impacto. As duas últimas desenham em texturas exibidas na interface.
- Camadas: 0 é o mundo, 1 são os hologramas da câmera de impacto, 2 são os brilhos aumentados para serem vistos de longe. O telescópio não vê a camada 2.
- Efeitos aditivos em `glow.wesl` devolvem alfa 0. O Bevy usa mistura pré-multiplicada, e qualquer alfa escurece o fundo.
- Partículas e traçantes vão em três malhas refeitas a cada quadro.
- Os quadros caem entre dois passos da simulação. Um efeito criado a partir de uma posição da simulação precisa passar por `Game::on_screen`, ou aparece deslocado alguns metros da nave.
- Os jatos de manobra em `fx.rs` são deduzidos do giro e do deslocamento da nave: acende o bocal cujo empurrão ajuda o movimento.
- O planeta e os anéis têm a luz do Sol gravada nas cores dos vértices, porque o Sol não se move.

## Nova classe de nave

1. Acrescente a variante em `ShipClass` e a função de layout em `spec.rs`.
2. Modele o casco em `hulls.rs`, na função da facção ou em uma própria.
3. Inclua a nave em `ShipClass::of` e em `ShipClass::tier`.
4. Rode os testes e o relatório de balanceamento.
