# Arquitetura

```text
src/
  main.rs        opções de linha de comando
  boarding.rs    abordagem das naves à deriva, na campanha
  career.rs      pesquisa, munição escolhida e escalação da carreira
  lineage.rs     lugar, ano, história e ascendência de cada nave no tabuleiro
  campaign.rs    regras da campanha e formato do salvamento
  store.rs       leitura e gravação de arquivos JSON
  update.rs      consulta, confere e instala versões novas
  net/           partidas pela rede
    link.rs      conexão, código da sala e envio de bytes, em thread própria
    wire.rs      mensagens e versão do protocolo
    host.rs      lado que decide: aplica os comandos dos convidados e manda o estado
    guest.rs     lado que acompanha: relógio e correções
  sim/           simulação, sem renderização
    mod.rs       Battle: passo fixo, colisões de tiros, eventos
    mission.rs   objetivos, reforços, ondas e registro de feitos
    scenario.rs  operações e modo sobrevivência
    field.rs     lugares, obstáculos, linha de visão e colisões entre naves
    spec.rs      nações, árvores de classes e tipos que descrevem uma nave
    arms.rs      mísseis, railguns, canhões, armas especiais e tipos de projétil
    signature.rs a arma que só uma nave tem
    fit.rs       peças da oficina: o que cada classe pode trocar e a nave que resulta
    stores.rs    paióis e o que cada classe pode levar
    yards/       desenho de cada classe: módulos, blindagem, armas, um arquivo por nação
    ship.rs      voo, energia, calor
    fuel.rs      tanques, vazamentos e a reserva de quem secou
    crew.rs      pessoas por setor, oficiais, equipes de conserto e baixas
    repair.rs    engenheiros: quem vai aonde, incêndios e consertos
    passages.rs  caminhos dentro do casco e passarelas entre as partes
    packing.rs   números curtos para a rede
    sense.rs     o que cada lado sabe das naves dos outros, e interferência
    share.rs     divide entre núcleos as perguntas de uma batalha grande
    train.rs     naves de apoio, petroleiros e a ogiva dirigida
    trial.rs     tiros de ensaio contra uma nave fora de batalha
    hangar.rs    esquadrilhas: ordens, lançamento, pouso e recarga
    special.rs   lasers, obuseiros, foguetes, minas, interferidores e canhões de bobinas
    damage.rs    trajeto de um projétil dentro da nave
    ordnance.rs  disparo e voo de tiros, mísseis e iscas
    ai.rs        comandante automático e ordens
    replica.rs   cópia de uma batalha decidida em outro computador
    navigation.rs  estabilização, rumo, parada, viagem até um ponto e rolagem das torres
    math.rs      interceptação, geometria, números aleatórios
  view/          tudo que aparece ou faz som
    game.rs      ponte entre a simulação e a tela, modos, início de batalha
    session.rs   pausa, tempo e relatório
    splash.rs    primeira tela, enquanto as texturas são pintadas em outras linhas de execução
    loading.rs   carregamento da abertura e de cada batalha
    update.rs    tela que cobre o menu durante uma atualização
    online.rs    sala, convites e ligação entre a rede e a batalha
    menu.rs      páginas do menu
    sprites.rs   traçantes, fumaça e clarões, desenhados pela placa
    sharpness.rs resolução automática da cena
    budget.rs    memória livre na placa e o que se simplifica quando ela acaba
    rescue.rs    falha da placa: guarda a batalha, reabre o jogo e volta a ela
    cache.rs     texturas e modelos guardados em disco
    meter.rs     medidas de desempenho no log
    quantity.rs  números que podem ser digitados
    reel.rs      filma uma batalha quadro a quadro
    roam.rs      câmera das gravações, que se mexe como a de quem joga
    muster.rs    frotas da batalha livre
    analysis.rs  análise de proteção
    chronicle.rs acertos guardados para o relatório
    tree.rs      árvore de tecnologia, carreira e nave em exibição
    munitions.rs paiol da oficina
    arcs.rs      para onde cada arma atira, em anéis em volta da nave da oficina
    workshop.rs  oficina: o que está em cada lugar da nave e a tabela do que cabe nele
    portraits.rs imagens das naves, embutidas, e das armas, desenhadas na abertura
    campaign.rs  mapa, porto e sinais
    lessons.rs   lições e o instrutor
    keys.rs      troca de teclas e controle
    settings.rs  preferências
    records.rs   recordes
    camera.rs    câmeras, teclado e mouse
    hud.rs       marcas sobre o mundo, avisos, registro e lista de teclas
    console.rs   painel de batalha: nossa nave, armas e alvo
    squad.rs     esquadra: quadrados no canto e mesa de comando no mapa
    scores.rs    placar, na batalha e no relatório
    bearing.rs   arcos em volta da mira que mostram de onde vieram os tiros
    plan.rs      planta de uma nave e o caminho de um tiro nela
    damage.rs    quadro de avarias
    flights.rs   caças: quadrados no canto, ordens em volta da mira e linhas na mesa do mapa
    ruins.rs     tocos queimados e pedaços das peças destruídas
    chart.rs     mapa tático em 3D
    reach.rs     régua de alcance do míssil
    radar.rs     radar
    markings.rs  nome, número e marcas de vitória pintados no casco
    ghost.rs     nave em raio-X, da análise de proteção
    ships.rs     entidades das naves e mísseis, modelos sob demanda
    wrecks.rs    cortes do casco e destroços
    rocks.rs     asteroides, gelo, destroços e tanques
    sky.rs       planeta, anéis, cor do sol e cauda do cometa
    fx.rs        traçantes, faíscas, gás, explosões
    audio.rs     gravações mixadas, avisos e música sintetizados
    world.rs     materiais, sol e estrelas
    hulls.rs     modelos das naves e peças comuns
    hulls/kit.rs    ferramentas de modelagem com o estilo de cada nação
    hulls/arsenal.rs  um modelo para cada arma e projétil
    hulls/decks.rs  porta-naves e caças
    hulls/train.rs  guerra eletrônica, apoio, civis e a estação
    hulls/trim.rs   placas, radiadores e baia que a oficina prende em qualquer casco
    hulls/mooring.rs  suportes que prendem peças soltas ao casco
    hulls/flush.rs  separa faces no mesmo plano, que piscariam
    hulls/earth.rs, venus.rs, saturn.rs  um modelo por classe
    hulls/signature.rs  modelos das armas que só uma nave tem
    hulls/yards.rs  cascos próprios das primeiras classes
    meshes.rs    construtor de malhas, oclusão, traçado de raios
    textures.rs  texturas e bandeiras pintadas por código, mapas dos planetas
    noise.rs     ruído que se repete, base das texturas
    blocks.rs    compressão BC1 e BC5
    ui.rs        letras, tintas de cada nação, botões e medidores
    glyphs.rs    pictogramas
    vistas.rs    vistas dos lugares, embutidas
    sheet.rs     ficha de uma nave, com armas e números
    tour.rs      passeio automático por todas as telas
    metal.wesl   shader da chapa de metal da interface
    bearing.wesl shader dos arcos
    glow.wesl    shader de pluma, atmosfera e holograma
    holes.wesl   shader do que se vê por dentro de um furo no casco
```

## Fluxo de um quadro

1. `camera.rs` lê a entrada e escreve os `Controls` da nave do jogador.
2. `step_battle` avança a simulação em passos de 1/60 s e recolhe os eventos.
3. HUD, efeitos, sons e relatório reagem aos eventos e leem o estado.
4. As posições são interpoladas entre os dois últimos passos e convertidas para `f32` em relação à nave do jogador.

A simulação não conhece a tela. O mesmo `Battle` roda em testes sem janela.

## Rever uma batalha

Uma batalha é a mesma sempre que a receita (`Plan`) e o que veio de fora são os mesmos. `Tape`, em `view/game.rs`, guarda os comandos da nossa nave, passo a passo, e as ordens à esquadra. "Rever" monta a batalha de novo e toca a fita, com a câmera de quem assiste. Lições e partidas com amigos ficam de fora: as primeiras mudam a batalha por conta própria, e nas outras os comandos dos convidados não estão na fita. A fita não é salva.

Cada trecho da fita diz se quem pilotava era a pessoa ou o piloto automático. Os comandos de uma pessoa já estão na nave quando os outros capitães decidem, e os do piloto automático chegam junto com os deles (`Battle::script`). Trocar a ordem muda o que os aliados veem e separa o replay da batalha.

Um campo novo em `Controls` já entra na fita. Qualquer outra mudança feita na batalha pela tela precisa entrar também, ou o replay toma outro rumo; `a_tape_gives_the_same_battle_again` confere isso.

## Batalhas grandes

As pessoas não são simuladas uma a uma. `Squad` guarda quantas há em cada setor de um compartimento, e as baixas são sorteadas de uma vez (`Rng::binomial`). O custo depende do número de compartimentos, então 2.250 pessoas custam quase o mesmo que 20.

Com 64 naves há até 15 mil projéteis no ar. Medido em uma GTX 1050 com um Ryzen 7 1800X, o jogo fica em 60 quadros por segundo, com cerca de 14 ms de trabalho na linha principal no pior momento, 1,2 GB de memória e de 560 a 680 MB na placa. A folga maior é da placa: o que costuma atrasar é o processador. `--meter` escreve essas medidas no log a cada segundo, e `cargo test --lib fleet_report -- --ignored --nocapture` mostra quanto custa um passo da simulação.

- Cada projétil só é comparado com o que está na mesma faixa do campo (`Lane`, em `sim/mod.rs`).
- As decisões dos capitães, a mira dos canhões e a triagem dos projéteis são divididas entre núcleos (`sim/share.rs`), em threads que ficam abertas. Essas partes só leem o campo de batalha, e as respostas voltam em ordem, então a batalha é a mesma em qualquer computador.
- Cada nave tem três modelos (`Detail`, em `view/ships.rs`). Abaixo de 15% da altura da tela, o casco perde o que é menor que um ponto e as torres viram parte dele. Abaixo de 6,5%, sobram poucos milhares de triângulos, sem chamas nem radiadores. A nave seguida, o alvo e os destroços têm sempre o modelo completo. Cada modelo é uma entidade sem pai comum, para que os escondidos não precisem acompanhar a nave.
- Traçantes, faíscas, fumaça e clarões vão para a placa como registros de 48 bytes, e `sprites.wesl` calcula os cantos de cada um e desenha fogo, gás, cascas e clarões a partir de uma textura de ruído (`cloud_noise`). Refazer as malhas no processador custava 8 ms por quadro, somadas a linha principal e a do desenho.
- `sharpness.rs` reduz a cena a até 70% da largura e da altura quando a placa passa do tempo de um quadro, e `upscale.wesl` a espalha de volta antes do brilho. A interface fica fora disso. Se o atraso for do processador, nada muda, porque desenhar menos pontos não ajudaria.
- `budget.rs` lê a cada meio segundo quanta memória resta na placa, somados todos os programas. Há três simplificações, na ordem em que se notam menos: sombras com metade da resolução, bordas com metade da suavização e bordas sem suavização, cerca de 115 MB ao todo. Mudar a suavização faz a placa preparar os materiais de novo, e as naves somem por quase um segundo. Por isso ela é decidida atrás da tela de carregamento, quando restam menos de 256 MB. Durante a luta, com menos de 128 MB, só as sombras mudam, e com menos de 64 MB tudo é simplificado de uma vez, para o jogo não fechar. Nada volta até a batalha acabar, e as preferências salvas não mudam. A leitura vem do driver da NVIDIA ou, em placas AMD no Linux, de um arquivo do sistema. Nas outras placas não há leitura, e só vale o resgate, abaixo.
- A memória da placa é reservada em blocos de 8 MB. Com os de 64 MB, o tamanho que o wgpu escolhe para economizar, uma batalha de 64 naves reservava quase 200 MB a mais, e o que era liberado não voltava para a placa.
- O telescópio é desenhado um quadro sim, outro não. No `--meter`, o custo dele aparece separado, com `telescope:` na frente.
- As cópias menores das texturas guardam a aspereza do relevo que elas perderam (`steadied`, em `textures.rs`), para as chapas distantes não cintilarem.
- Um furo é um pedaço de malha plana sobre o casco. O shader segue o olhar para dentro e desenha a borda rasgada e as cavernas atrás dela, então não há geometria a mais. Cada nave guarda os 40 mais recentes.
- As malhas vão comprimidas para a placa: 28 bytes por vértice, contra 64. As posições ficam de fora, porque com elas comprimidas os cascos somem da tela.
- O casco detalhado de uma classe só fica na placa enquanto alguém está perto de uma nave dela, ou ela é o alvo ou a nave seguida (`CloseUps`, em `view/ships.rs`). Ele sai 12 s depois da última vez, e o modelo intermediário aparece até ele voltar, dois ou três quadros depois.
- Os pedaços de uma nave destruída só vão para a placa quando a primeira daquela classe explode, e saem 75 s depois, quando o destroço some. Se ainda há naves da classe, eles são cortados de novo na memória principal. Três classes são cortadas por vez.
- Medido em 2026-12-29, com 32 naves dos postos IX e X: o pico do jogo na placa caiu de 925 para cerca de 800 MB, e o uso depois de quatro minutos, de 880 para cerca de 670 MB. Reduzir os blocos de malha (`max_slab_size`) não economizou nada, e blocos de 8 MB derrubaram o jogo.

Depois de mexer no desenho, abra as capturas e confira se as naves aparecem: um quadro sem elas também roda mais rápido.

## Quando a placa de vídeo falha

O Bevy fecha o jogo se a placa ficar sem memória, e muitas vezes o wgpu entra em pânico antes, no mesmo quadro. Não dá para contar com o momento da falha para salvar. Por isso `rescue.rs` grava a batalha enquanto ela acontece: `interrupted.bin` começa com a receita (`Plan`) e recebe, a cada segundo, o trecho novo da fita (`Tape`). Fechar o jogo do jeito normal ou terminar a batalha apaga o arquivo.

Na falha, o jogo reabre e oferece a volta. Ela luta a batalha de novo em outra thread, sem desenhar, até o último trecho gravado, e confere se a nossa nave terminou no mesmo lugar. O arquivo só vale para a mesma compilação.

- A campanha volta a como estava antes da batalha, sem as avarias de quem fecha o jogo no meio. Se o jogo sumiu sem dizer por quê, as avarias só valem para quem escolhe não voltar.
- Lições e partidas com amigos não têm como ser refeitas. O jogo só reabre e explica.
- Depois de uma falha por falta de memória, as batalhas já começam com tudo simplificado até o jogo ser fechado.
- Se o jogo reaberto falhar de novo em menos de um minuto, ele fica fechado, para não reabrir sem parar. A mensagem aparece na próxima abertura.

Para ensaiar em uma placa folgada, `--card 40` faz o jogo contar só com 40% da memória dela. As simplificações entram mais cedo e, quando essa parte enche, ele pede um bloco grande demais, que o driver recusa com o mesmo erro de uma placa cheia. Com `--demo` junto, a batalha começa sozinha, com a nossa nave parada, e é gravada como a de quem joga.

## Páginas dos menus

`show_page`, em `view/menu.rs`, apaga a página e a monta de novo a cada mudança. Isso só não aparece se tudo o que a completa rodar no mesmo quadro: quem monta fica em `Drawing::Build`, quem escreve textos que dependem de outra coisa, em `Drawing::Fill`, e quem pinta conforme o cursor, em `PostUpdate`, depois do layout. Um botão recém-criado ainda não sabe que está sob o cursor, e `is_under` responde por ele.

Duas mudanças não passam por aí, porque se repetem muito: outra nave da mesma nação na árvore (`move_choice`) e o lado de alguém na sala (`light_letters`). Um teste compara a árvore mudada aos poucos com a mesma árvore montada do zero.

## Batalha pela rede

Um computador cria a sala e roda a batalha de verdade. Os outros constroem a mesma batalha a partir da receita (`Start`: modo, escolhas, semente e, na campanha, o salvamento) e a transformam em cópia com `Battle::follow`.

- **Relógio adiantado.** O convidado roda alguns passos à frente do anfitrião, o bastante para os comandos dele chegarem três passos antes de serem usados. O anfitrião informa essa folga em cada boletim, e o convidado acelera ou desacelera até 6% para mantê-la. Assim a própria nave responde na hora.
- **Previsão.** A cópia usa a mesma física de voo (`Ship::coast`), sem sorteios e sem dano. Como as naves têm muita inércia, a posição prevista erra por pouco.
- **Correção.** Vinte vezes por segundo cada convidado recebe um boletim (`Report`) feito para ele (`Audience`). A nave dele, o alvo e as doze mais próximas vêm em todos; as outras, em um a cada três. O que há dentro das naves vem a cada quarto de segundo para a dele e o alvo, e a cada segundo para o resto. Dos mísseis vai a lista dos que ainda voam e o estado de um quarto deles, porque a cópia os conduz pelas mesmas regras. Uma isca só é informada ao nascer. `Battle::correct` refaz o voo desde aquele instante e puxa a cópia 30% em direção ao resultado; acima de 60 m, ela salta.
- **Tamanho.** `sim/packing.rs` encurta os números: posições em relação à nave de quem recebe, em passos de 3 cm, e direções em 3 ou 6 bytes. Com 64 naves são cerca de 100 KB/s por convidado, com pico perto de 180. `cargo test --lib traffic_report -- --ignored --nocapture` mede isso.
- **Notícias.** O que não pode se perder (acertos, avarias, tiros de railgun, reforços, resultado) vai em ordem e com garantia (`News`).
- **Tiros.** O disparo do convidado aparece na tela dele na hora. Quem decide se acertou é o anfitrião.
- **Desconfiança.** Tudo que chega é validado: direções normalizadas, índices conferidos, tamanhos limitados. Um dado novo que cite uma nave precisa da mesma conferência, em `Event::fits`, `Tally::fits` ou `Torpedo::is_sound`. A cópia aceita até 400 naves (`MAX_ROSTER`), contando as destruídas.
- **Lugares na sala.** Quem se conecta tem 8 segundos para se apresentar com a versão certa, ou perde o lugar. A pista `Steady` guarda até 1.024 mensagens por pessoa; quando enche, o anfitrião encerra a conexão, e o jogo do convidado tenta voltar.

Duas pistas de envio em `link.rs`: `Steady`, em ordem e garantida, e `Swift`, em que só o mais novo importa. Mensagens grandes da pista rápida vão cada uma em um fluxo próprio, para um pacote perdido não segurar as outras.

`net/guest.rs` tem testes com atraso e perda simulados, sem rede. `--host` e `--join` ensaiam com dois processos.

## Coordenadas

No espaço da nave, a proa aponta para -Z, a popa para +Z e o dorso para +Y, em metros. `spec.rs` descreve volumes de casco e módulos nesse espaço, e `hulls.rs` modela por cima dos mesmos números. Ao mover um módulo, confira os dois: os testes de `hulls.rs` acusam torres soltas e cascos sem volume.

## Renderização

- Duas câmeras: a principal e o telescópio do alvo, que desenha em uma textura exibida na interface.
- A análise de proteção usa a câmera principal e uma nave em raio-X (`spawn_ghost`). A conta é a da batalha: `sim/trial.rs` chama `strike` e a ogiva dos mísseis, 40 vezes por linha de tiro.
- Camadas: 0 é o mundo, 2 são os brilhos aumentados para serem vistos de longe. O telescópio não vê a camada 2.
- Efeitos aditivos em `glow.wesl` devolvem alfa 0. O Bevy usa mistura pré-multiplicada, e qualquer alfa escurece o fundo.
- Os quadros caem entre dois passos da simulação. Um efeito criado a partir de uma posição da simulação precisa passar por `Game::on_screen`, ou aparece deslocado alguns metros da nave.
- Um efeito de longe usa menos partículas (`Fx::detail`). `burst_in_vacuum` é o que explode no espaço aberto, e `explosion`, o que explode em um casco e por isso queima.
- As queimaduras (`Scars`, em `ships.rs`) são recortadas da própria malha do casco e formam uma malha só por nave.
- Os jatos de manobra em `fx.rs` são deduzidos do giro e do deslocamento da nave: acende o bocal cujo empurrão ajuda o movimento.
- O mapa é a câmera principal vista de fora, com linhas de `Gizmos` na camada 2. Não há uma segunda cena.
- Os destroços são cortados em outra thread quando uma classe aparece na batalha, e as malhas são compartilhadas entre naves da mesma classe. `scatter` divide só os triângulos que o rasgo atravessa. O brilho da borda é uma textura estreita aplicada pela distância até o corte.
- O planeta e os anéis têm a luz do Sol gravada nas cores dos vértices, porque o Sol não se move.

## Superfícies

As texturas dos cascos, das máquinas e das rochas têm 2048 × 2048, com 128 texels por metro. `blocks.rs` as comprime na abertura: BC1 para cor e para oclusão, rugosidade e metal, e BC5 para as normais. Cada superfície ocupa 11 MB na placa de vídeo, contra 17 MB das antigas, que tinham metade da resolução e nenhuma compressão. Os mapas dos planetas são fotografias em `assets/planets`. O da Terra tem 8192 × 4096, com as nuvens, e os outros têm até 4096 × 2048. O mapa do lugar escolhido é aberto e comprimido em BC1 em outra thread, e só o atual fica na memória.

## Imagens e sons embutidos

Cinco conjuntos ficam prontos em `assets/` porque demorariam para ser feitos na abertura. Os testes acusam quando os três primeiros ficam diferentes do que o código desenha.

| Arquivo | O que é | Como refazer |
| --- | --- | --- |
| `portraits.png` | um cartão por classe, na ordem de `ShipClass::EVERY` | `cargo test --lib pack_portraits -- --ignored` |
| `places.jpg` | uma vista por lugar, na ordem de `Place::ALL` | `cargo test --lib pack_places -- --ignored` |
| `moorings.txt` | suportes que prendem peças soltas ao casco | `cargo test --lib pack_moorings -- --ignored`, antes dos cartões |
| `planets/` | mapas dos planetas | a origem e as mudanças estão em `LICENSE.txt` |
| `sounds/` | efeitos sonoros | `scripts/sounds.py PASTA`, com as gravações citadas em `LICENSE.txt` |

## Nova classe de nave

1. Acrescente a classe a uma linha de `fleet!`, em `spec.rs`. Nação, linha e posto vêm da posição. Cada linha tem dez; porta-naves e naves de guerra eletrônica e apoio têm listas à parte.
2. Desenhe o interior em `sim/yards/`, com `Layout`. `launch` calcula tripulação, motor e tamanho; `guns`, `missiles` e `engines` ajustam o resto. Ligue a função em `drawing`.
3. Modele o casco em `view/hulls/`, com `Kit`, e ligue a função em `assemble`. Comece pelo que a nave faz: cada uma tem uma silhueta própria.
4. Dê a ela um lugar no tabuleiro, em `lineage.rs`, e uma lista de munição, em `options`, de `stores.rs`.
5. Refaça os suportes com `pack_moorings`, compile de novo e refaça os cartões com `pack_portraits`.
6. Rode os testes. Eles conferem se cada arma atira sem atravessar o próprio casco, se nada flutua e se o modelo coincide com o volume atingível.
7. Olhe a nave: `GALLERY=earth:3 cargo test --lib gallery -- --ignored` desenha a linha inteira em `target/gallery`, sem abrir o jogo. A linha 7 mostra as naves dos postos IX e X, a 5, os porta-naves e os caças, e a 6, as naves de guerra eletrônica, de apoio, as civis e as estações.
   Naves de mais de 220 m ficam em `sim/yards/giants/` e `view/hulls/giants/`. O desenho dos detalhes é sorteado por `ShipClass::serial`: uma classe nova recebe o número seguinte, e as antigas não mudam.
8. Rode o relatório de balanceamento e aumente `PROTOCOL`.

## Nova arma

1. Acrescente a arma em `sim/arms.rs`, no fim da lista da nação. Se for de uma nave só, vai no fim da tabela, e a dona, em `sim/signature.rs`.
2. Modele-a em `view/hulls/arsenal.rs` ou, se for de uma nave só, em `view/hulls/signature.rs`. A silhueta segue a função, e um teste recusa dois mísseis parecidos. Os canos terminam onde os tiros nascem.
3. Olhe o resultado: `cargo test --lib kit_sheet -- --ignored` desenha todas em `target/gallery/kit.png`.

A imagem dos menus e da barra de armas sai do mesmo modelo.

## Inicialização

`splash.rs` põe o agendamento `Boot` no lugar do `Main`. Ele só desenha a primeira tela e, depois que ela aparece, manda pintar as texturas e as imagens fora da linha principal. `cache.rs` guarda as texturas dos cascos, das rochas e das bandeiras em `~/.cache/expansion`, ou em `%LOCALAPPDATA%\expansion\cache` no Windows, e um arquivo só vale se o código que pinta for o mesmo. Os modelos ficam ao lado delas, como diz "Modelos guardados". Quando os `Drafts` chegam, o `Main` começa, e só aí rodam os sistemas de `PreStartup` e `Startup`. Um trabalho novo e demorado na abertura deve entrar em `Drafts::paint`. O que roda em `First`, `PreUpdate`, `PostUpdate` ou `Last` já é chamado durante a primeira tela, antes de existirem `Style` e `Palette`.

`loading.rs` cobre a tela enquanto faltam modelos e enquanto a placa de vídeo prepara materiais (`Unready`). Na batalha, ele segura o relógio por `hold.loading`, e o convidado de uma partida pela rede só avisa que está pronto depois disso.

Os modelos das naves são feitos sob demanda em metade dos núcleos (`Slipway`), porque são 179. Na árvore, parar o cursor sobre uma nave já começa o modelo dela, e uma imagem fica no lugar até ele chegar. Uma batalha que precise de um modelo ainda inexistente espera por ele. Os últimos 14 ficam na memória principal, e só as classes da batalha, ou a nave do menu, ocupam a placa de vídeo. `cargo test --lib startup_report -- --ignored --nocapture` mostra quanto custa cada etapa.

## Modelos guardados

`cache::model` grava em `models/`, dentro da pasta de cache, cada casco (`Drawing`), cada conjunto de peças da oficina (`Outfit`) e o arsenal. O que vai para o disco é a malha antes de `into_mesh`, porque a versão compactada do Bevy guarda dados que a serialização dele perde. Na leitura, a malha é compactada de novo e o `Bvh` é refeito.

- **Validade.** Um modelo depende de quase todo o código, então só vale para a compilação que o fez. `build.rs` resume `src/`, `Cargo.lock` e `moorings.txt` em `EXPANSION_BUILD`, que vai no começo de cada arquivo. Na abertura, `cache::retire` apaga os modelos de outras versões.
- **Limite.** A pasta inteira ocupa até 1 GB (`LIMIT`). Ao passar disso, saem os modelos usados há mais tempo. A data de modificação do arquivo diz quando ele foi usado, e por isso é renovada a cada leitura. As texturas nunca saem.
- **Configurações.** A última linha do formulário mostra o tamanho da pasta e tem o botão "Apagar", que só remove arquivos `.tex`, `.mesh` e `.tmp`. O que está em uso continua na memória.

Para ensaiar sem mexer no cache de quem usa o computador, aponte `XDG_CACHE_HOME` para uma pasta temporária.

## Salvamento

`store.rs` grava JSON na pasta de dados do sistema, em um arquivo temporário que depois é renomeado. Preferências, recordes e carreira completam campos ausentes com o valor padrão. A campanha tem número de versão: aumente `VERSION` em `campaign.rs` ao mudar o formato ou o número de módulos de uma classe, e os salvamentos antigos passam a ser recusados. Um arquivo ilegível ou recusado vira `nome.old-1.json`, para o próximo salvamento não gravar por cima.

`tests/saves` tem os arquivos que cada versão publicada gravava, com todos os campos fora do valor padrão. Os testes `published_saves_still_load` exigem que eles abram sem perder nada. Antes de mudar um tipo salvo:

- Campo novo: precisa de valor padrão.
- Campo ou variante com outro nome: mantenha o nome gravado com `#[serde(rename = "...")]`.
- Classe de nave: o identificador em `fleet!` é o que fica gravado e não pode mudar nem sair da lista. O nome mostrado, ao lado dele, pode.
- Campo removido: cite-o na lista de descartados do teste, como `flight_assist` em `settings.rs`.
- Não edite os arquivos de uma versão publicada. `scripts/publish.sh` acrescenta os da versão nova.

## Publicação e atualização

`scripts/publish.sh` começa por `scripts/check-release.sh`, que compara o código com a última versão publicada e recusa a publicação se:

- `CHANGELOG.md` não tem nada em "Não publicado";
- a simulação, a rede, a campanha, a carreira ou `view/game.rs` mudaram e `PROTOCOL` não. Se as duas versões ainda jogam juntas, `--same-protocol` confirma isso;
- algum arquivo de uma versão antiga em `tests/saves` mudou;
- a simulação ou a campanha mudaram e falta o relatório da versão em `docs/balance`. `--skip-balance` publica sem ele.

Depois rodam formatação, Clippy, `cargo deny` e testes, e só então algum arquivo é alterado. O texto do `CHANGELOG.md` vira a nota da versão.

O script compila para os dois sistemas com `EXPANSION_OFFICIAL=1`, comprime os executáveis com zstd e chama `examples/release.rs`, que escreve `update.bin`: 64 bytes de assinatura e depois a versão, o tamanho e o hash de cada pacote. Tudo sobe como rascunho para `expansion-releases` e só então fica visível.

No jogo, `update.rs` roda em uma thread própria: baixa `update.bin` da última versão, confere a assinatura com a chave pública embutida, compara as versões, baixa o pacote do sistema, confere o hash, renomeia o executável atual para `.old` e grava o novo no lugar. `view/update.rs` mostra o andamento e reabre o jogo, que apaga o `.old` na abertura seguinte.

Para publicar uma versão própria, a partir de uma cópia do projeto:

1. Crie uma chave com `cargo run --example release -- key ~/.config/expansion/release.key`. O comando mostra a parte pública. O arquivo é secreto e não pode ir para o repositório: quem o tiver pode mandar uma atualização a todos os jogadores, e sem ele os jogos já instalados recusam as próximas versões.
2. Ponha a parte pública em `SIGNER` e o endereço do seu repositório de versões em `RELEASES`, em `src/update.rs`.
3. Ponha o mesmo repositório em `releases`, em `scripts/publish.sh`.

Compilações comuns não se atualizam. Para ensaiar sem publicar, aponte `EXPANSION_RELEASES` para um servidor local com os mesmos caminhos do GitHub (`latest/download/update.bin` e `download/v…/…`).

## Teclas

O jogo inteiro pergunta pelas teclas originais. `view/keys.rs` fica antes dele e troca a tecla apertada pela que ela significa, só durante a batalha. Um controle faz o mesmo: cada botão aperta uma tecla. Por isso uma ação nova precisa de uma linha em `COLUMNS`, com a tecla, o nome dela e o que faz, e um texto que cite uma tecla a escreve entre chaves, como em "Aperte {M}", e passa por `say`.

## Ver sem jogar

Estas opções abrem uma tela ou uma batalha direto. Use uma pasta de dados separada, para não mexer nos seus salvamentos:

```bash
export XDG_DATA_HOME=/caminho/temporario
cargo run -- --tour                                   # percorre todas as telas e modos e fecha
cargo run -- --page 3 --shot /caminho/a.png 4         # captura uma página do menu
cargo run -- --album /caminho/pasta                   # uma captura de cada página do menu
cargo run -- --demo --mode 2 --rate 4 --shot /caminho/b.png 8 --burst 6
```

| Opção | Efeito |
| --- | --- |
| `--demo` | o computador pilota todas as naves |
| `--roam` | com `--demo`, a câmera se mexe como a de quem joga: olha em volta, aproxima no alvo e troca a arma na mão. Serve para gravar vídeos |
| `--at` | canto da janela na área de trabalho, em pixels: `--at 0 0` ocupa o monitor que começa ali, em vez do principal |
| `--mode` | 0 livre, 1 a 12 operações, 20 sobrevivência, 21 carreira, 22 campo de tiro, 30 a 34 lições |
| `--place` | posição em `Place::ALL` |
| `--ship` | posição em `ShipClass::ALL` |
| `--fit` | peças da nave de `--ship`, um dígito por linha da oficina: railgun, canhão, arma especial, casco, radiador e baia, e um sétimo para a pintura. `000111` são placas extras, painéis blindados e tanque de calor |
| `--preset` | na batalha livre: 0 duelo, 1 esquadras, 2 três nações, 3 e 4 frotas de 16 e de 32 |
| `--distance` | metros entre os lados |
| `--skill` | habilidade das tripulações inimigas, em porcentagem; abaixo de 35 os sensores revelam tudo |
| `--rate` | velocidade do tempo |
| `--slot` | na oficina: de 0 (railgun) a 6 (paiol) |
| `--page` | página do menu, de 0 (início) a 12 (teclas); 7 é com amigos, 8, carreira, 9, a árvore e 10, oficina |
| `--shot` | arquivo e segundos de espera |
| `--album` | pasta onde salvar uma captura de cada página do menu, numa só abertura |
| `--burst` | número de capturas, com 2 s de intervalo |
| `--doom` | explode a nave do jogador depois desse tempo de batalha, em segundos |
| `--chart` | abre o mapa tático |
| `--board` | abre o quadro de avarias |
| `--scores` | mantém o placar aberto |
| `--weapon` | arma na mão, de 1 a 5; 6 abre as ordens dos caças |
| `--pause` | abre o menu de pausa |
| `--keys` | abre a lista completa de teclas |
| `--film` | pasta, início e fim em segundos de batalha: salva cada quadro desse trecho, sem interface, com o relógio manual |
| `--seed` | faz a batalha acontecer sempre do mesmo jeito |
| `--meter` | escreve no log, a cada segundo, quadros, tempo da linha principal e da placa, memória usada, memória livre na placa (`left`), simplificações em vigor (`thrift`) e resolução |
| `--card` | porcentagem da memória da placa que o jogo pode usar, para ensaiar uma placa menor |
| `--host` | abre uma sala e escreve o código no log; com `--page`, mostra essa página com a sala aberta; com `--demo`, inicia quando alguém entra |
| `--guests` | com `--host --demo`, quantas pessoas esperar |
| `--join` | entra na sala do código |

Faça uma captura por vez: em paralelo, os modelos demoram a carregar e a imagem sai vazia.

`cargo test` não recompila o binário: rode `cargo build` antes de conferir algo na tela.
