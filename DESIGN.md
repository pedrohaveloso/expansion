---
name: Expansion
description: A interface é uma peça da nave, feita de metal
colors:
  jogo-mark: "#F0A05A"
  coalizao-field: "#283235"
  coalizao-lift: "#3A474C"
  coalizao-deep: "#12181A"
  coalizao-edge: "#5B696C"
  coalizao-mark: "#CFAE69"
  coalizao-paint: "#4A6B9C"
  coalizao-band: "#D9B25C"
  diretorio-field: "#352829"
  diretorio-lift: "#4A393B"
  diretorio-deep: "#181112"
  diretorio-edge: "#77605F"
  diretorio-mark: "#E39A5C"
  diretorio-paint: "#8E3040"
  diretorio-band: "#DD8C4D"
  frente-field: "#2B3125"
  frente-lift: "#3E4535"
  frente-deep: "#13160F"
  frente-edge: "#667052"
  frente-mark: "#7FC3B1"
  frente-paint: "#2F8579"
  frente-band: "#D3A765"
  pale: "#E6E5DA"
  soft: "#B0BAB6"
typography:
  display:
    fontFamily: "IBM Plex Sans Condensed"
    fontWeight: 600
    fontSize: "52px"
  label:
    fontFamily: "IBM Plex Sans Condensed"
    fontWeight: 600
    fontSize: "20px"
  body:
    fontFamily: "IBM Plex Sans Condensed"
    fontWeight: 500
    fontSize: "18px"
    fontFeature: "tnum"
rounded:
  none: "0px"
spacing:
  joined: "2px"
  tight: "8px"
  group: "18px"
  plate: "48px"
components:
  button-primary:
    backgroundColor: "{colors.pale}"
    height: "52px"
    padding: "0 22px"
  button-plain:
    backgroundColor: "{colors.coalizao-lift}"
    textColor: "{colors.pale}"
    height: "52px"
  button-chosen:
    backgroundColor: "{colors.pale}"
---

# Sistema visual

O código é a fonte: metais, letras e peças ficam em `src/view/ui.rs`. O projeto do jogo em si está em `docs/design.md`, e o que o produto é, em `PRODUCT.md`.

## Overview

A interface é uma peça da nave: chapa de metal pintada, com um veio fino, uma borda clara no alto e um fio escuro em volta. Os menus são de grafite, com o laranja do ícone do jogo, sempre iguais. Na batalha o painel é feito da liga da nação da nave: aço na Coalizão, ferro no Diretório e bronze na Frente.

O metal é quase sem cor de propósito. O que é vivo na tela quer dizer alguma coisa: dano, inimigo, aliado ou comparação.

## Colors

Cada metal tem sete tintas (`Livery`): o do jogo (`Livery::house`), usado nos menus, e os das três nações (`Livery::of`), usados na batalha.

- **field**: a chapa, no meio dela. O alto é um pouco mais claro, e o pé, mais escuro (`metal.wesl`).
- **lift**: o que se ergue da chapa, como botões, a arma na mão e chaves ligadas.
- **deep**: o que afunda nela, como o radar e o fundo das plantas.
- **edge**: a borda do metal e linhas finas.
- **mark**: postos, progresso e prêmios.
- **paint** e **band**: as duas faixas dos cascos. Aparecem só nas encostas do painel de batalha.

`pale` e `soft` são as mesmas em todos: texto principal e secundário. `pale` também preenche a ação principal e o que está escolhido, com letra escura.

Os sinais valem em qualquer tela: `WARN` é danificado ou perto do limite, `HARM` preenche o que está para falhar, `BAD` escreve sobre o que se perdeu ou piorou, `GOOD` é melhor do que aquilo com que se compara, e `FRIEND` e `FOE` são os lados. Sempre vêm com uma palavra, um número ou uma forma. Peça inteira não recebe cor.

Os testes de `src/view/ui.rs` exigem contraste de pelo menos 4,5:1 em todas as combinações de texto e fundo. No painel de batalha, que é translúcido, a conta inclui um planeta iluminado atrás: 4,5:1 para o texto principal e 3:1 para o secundário.

## Typography

IBM Plex Sans Condensed, em dois pesos: 600 para títulos, nomes, controles e números (`bold`) e 500 para o resto (`text`). Os algarismos têm largura fixa. Nada abaixo de 18 px em 1080 linhas; `ui.rs` recusa um tamanho menor. O nome pintado no casco usa a mesma letra. Ela não tem o delta grego: na tela, a variação de velocidade se escreve com `∆` (U+2206). Um título de coluna precisa caber na coluna, e um teste mede cada um com as letras de verdade (`measure`, em `ui.rs`).

## Layout

### Menus

A chapa fica à esquerda, e a cena do lugar escolhido, com a nave, ocupa o resto. As páginas de dentro têm a mesma largura (`PLATE_WIDTH`), a mesma margem e o botão de voltar no mesmo lugar. A primeira página é uma coluna estreita com o ícone do jogo e um pictograma por opção, a oficina tem uma coluna e uma tabela, e a campanha põe o mapa sobre as estrelas. A ficha da nave fica numa chapa própria, encostada na página e com largura fixa (`spawn_sheet`), e a nave é centralizada no espaço que sobra acima dela.

Uma página chega inteira à tela: é montada, preenchida e pintada no mesmo quadro (`Drawing`, em `ui.rs`). O que se clica muitas vezes seguidas muda só o que é preciso: na árvore, os dois cartões, as linhas deles e a ficha; na sala, as letras dos lados.

Voltar leva para onde a página foi aberta (`way_back`, em `menu.rs`). Com uma sala aberta, as páginas de batalha voltam para a sala.

A ação principal fica no pé da chapa. A primeira página destaca um único próximo passo: a primeira lição, a viagem em andamento ou a carreira.

As telas são desenhadas para as medidas `MENU` e `BATTLE`, em `src/view/settings.rs`. Uma tela nova precisa caber nelas: o jogo reduz a interface para que essas medidas sempre caibam na janela.

### Batalha

Uma chapa só atravessa o pé da tela (`src/view/console.rs`), com um vão no meio para a nave de quem joga. O topo e os lados ficam livres. A chapa deixa passar um quarto do que está atrás (`GLASS`, em `ui.rs`); as faixas, a borda, o radar, as plantas e a luneta continuam opacos. A nave fica logo abaixo da mira e acima do painel (`RISE`, em `camera.rs`).

- **À esquerda, nós:** radar, planta da nossa nave, tripulação, calor e propelente. A barra da tripulação tem uma marca no mínimo que ainda opera a nave.
- **No centro:** velocidade, potência, armas e chaves (iscas, radiadores, ar, energia e baia).
- **À direita, o alvo:** nome, planta virada para nós, luneta e a régua de alcance do míssil.
- **No alto:** o objetivo e, abaixo dele, um só aviso de cada vez.
- **No canto direito do alto:** um quadrado por nave da esquadra, com a ordem que ela segue e uma marca se estiver danificada (`src/view/squad.rs`). As ordens ficam no mapa. Quem tem hangar vê ali também um quadrado por esquadrilha: o caça, o que ela faz e quantos restam.
- **Acima do painel, à esquerda:** o registro, sem fundo.

A distância e o tempo de voo do tiro ficam ao lado do alvo, onde os olhos já estão.

Os nomes das coisas não ocupam a tela. Segurar `Alt` mostra o nome e a tecla de cada uma, e o nome das naves (`tag` e `Names`). Nas lições, eles ficam sempre à mostra.

Os rótulos sobre as naves procuram um lugar livre em volta de cada uma (`spread_out`, em `hud.rs`). O alvo escolhe primeiro, e quem fica sem lugar é contado ao lado do vizinho.

## Elevation & Depth

O metal tem luz de cima: um degradê suave, o veio e a borda clara. Não há brilho, fora da faixa que mostra a direção de um tiro, nem sombra projetada, só um contorno escuro que separa a chapa de um planeta claro atrás. Texto solto sobre o espaço leva uma sombra curta. O resto da profundidade vem de `deep`, `field` e `lift`.

## Shapes

Cantos retos e áreas cheias. As únicas diagonais são as encostas do painel de batalha, com as duas faixas da nação. Contorno só em quatro casos: nave que já pode ser pesquisada, parada em que a esquadra está, o casco na planta e a peça mirada.

## Components

- **Botões** (`Tone`): `Primary`, um por tela; `Plain`; `Quiet`, para listas; `Chosen`, a opção em vigor; `Danger`, para sair ou descartar.
- **Planta** (`src/view/plan.rs`): a mesma no painel, no quadro de avarias e no relatório. É um esquema, e não a sombra do modelo: quem divide o mesmo trecho do casco divide a altura, e o que é externo fica do lado de fora. Um teste confere em todas as classes que nenhuma peça cobre outra. Peça inteira é neutra, danificada é âmbar, crítica é vermelha e perdida é riscada. Fogo pisca.
- **Acerto**: uma linha branca entra pela planta até a última peça que o tiro quebrou, some depois de 3 s e volta no relatório. Um ricochete sai do casco.
- **Direção do tiro** (`src/view/bearing.rs`): uma faixa difusa em volta da mira mostra para que lado virar para achar quem acertou. No disco do meio, um pictograma diz o pior que o tiro fez: a peça quebrada, alguém ferido, o casco furado ou a chapa que segurou. Âmbar é o que não passou da blindagem, vermelho, o que entrou, e o tamanho diz o quanto doeu. Um inimigo tem uma faixa só, que se reforça a cada acerto e some em 3 s ou quando a vista chega nele. Dois do mesmo lado viram uma. Não diz quem atirou, e é a única coisa que brilha na interface, porque precisa ser notada sem ser procurada.
- **Quadro de avarias** (`src/view/damage.rs`): a planta grande, com porcentagem e engenheiros dentro de cada peça. O cursor diz para que ela serve, e o clique manda os engenheiros. Embaixo, as quatro prioridades.
- **Régua de alcance** (`src/view/reach.rs`): cheia até onde o acerto é certo, tracejada até o máximo. O pino mostra o alvo. No mapa, os dois círculos usam os mesmos traços.
- **Mapa** (`src/view/chart.rs`): o radar aberto sobre a batalha, acima do painel. Haste cheia é quem está acima do nosso nível, e tracejada, quem está abaixo. O caminho até um ponto é cheio enquanto a nave acelera e tracejado depois que ela vira para frear. O cursor muda com o que um clique faria.
- **Comando da esquadra** (`src/view/squad.rs`): uma mesa ao lado do mapa, com uma linha por nave: estado, ordem e distância. Clicar em uma linha ou na nave a escolhe, e `Shift` soma. Embaixo ficam as ordens, a formação e a distância de combate de quem está escolhido. Com alguém escolhido, um clique no mapa manda ir até o ponto ou atacar a inimiga, e uma linha liga cada nave ao que ela faz.
- **Placar** (`src/view/scores.rs`): aparece enquanto `Tab` está apertado, com uma coluna por lado, quem ainda luta no alto e o que cada nave fez. É a mesma tabela da página "Naves" do relatório.
- **Contato**: uma nave não identificada mantém o vermelho, com "Contato" e um número no lugar do nome. Abaixo de 35% de rastreio, o quadro é tracejado e apagado, a distância vem arredondada, como em "~14 km", a planta é uma caixa tracejada vazia e a luneta escurece.
- **Opções lado a lado**: juntas, a 2 px, com a escolhida em `pale`.
- **Oficina** (`src/view/workshop.rs`): a coluna lista o que está em cada lugar da nave, e a tabela só mostra as opções do lugar escolhido. Cada coluna é um número com uma barra fina, verde ou vermelha em relação ao que está instalado. Passar o cursor prova a peça na nave e nos números do canto. Uma linha liga o lugar à peça na nave, e sobre uma arma dois anéis (`src/view/arcs.rs`) mostram para onde ela atira. O paiol segue o mesmo molde (`munitions.rs`).
- **Chaves do painel**: a barra no pé enche enquanto as iscas não podem sair de novo, enquanto o tanque de calor recebe calor e conforme os radiadores abrem. Durante a espera das iscas, o ícone fica apagado.
- **Relatório** (`src/view/session.rs` e `chronicle.rs`): a planta de quem levou o tiro, o caminho dele, uma frase e a linha do tempo com os outros acertos. "Naves" mostra o placar.
- **Sala** (`src/view/online.rs`): cada lugar tem as letras A, B e C. O anfitrião muda a de todos, e cada convidado, a sua. Dois botões põem todo mundo do mesmo lado ou separam.
- **Pictogramas** (`src/view/glyphs.rs`): grade de 24 com um só peso de traço. Um assunto novo ganha um pictograma novo.
- **Armas** (`src/view/hulls/arsenal.rs`): cada arma e cada projétil tem modelo próprio. A imagem da interface sai do mesmo modelo que aparece na batalha.
- **Locais** (`src/view/vistas.rs`): vistas pintadas com os mesmos planetas do céu. Também servem de fundo às eras da árvore.
- **Tabuleiro** (`src/view/tree.rs`): eras em faixas, cartões de 138 px e linhas que passam por trás dos títulos. O caminho até a nave escolhida fica em `pale`.
- **Espera**: enquanto um modelo carrega, a imagem da nave ocupa o lugar dele, com uma linha em movimento. A nave anterior some na hora.
- **Carregamento** (`src/view/splash.rs`, `src/view/loading.rs`): chapa com título, imagem e uma linha de progresso. Na abertura a imagem é a da nave em uso. Antes da batalha aparecem o lugar e as classes em campo, cada uma apagada até o modelo ficar pronto. Nenhuma frase de espera.
- **Frotas** (`src/view/muster.rs`): uma coluna por nação, com bandeira, total e lado no alto e "Adicionar nave" no pé. As linhas seguem a ordem da árvore. Acima delas ficam os modos; nos de divisão igual, o total de naves aparece entre − e +, com cinco atalhos ao lado, e em "Duelo" e "Esquadras" duas bandeiras escolhem o inimigo. Com uma sala aberta, uma linha mostra o lado de cada pessoa. A lista rola dentro da coluna, com uma marca fina na borda, para que o pé da página nunca saia da tela.
- **Quantidade** (`src/view/quantity.rs`): um número entre − e +, com um traço embaixo que mostra que dá para digitar. Enter, Tab ou um clique fora confirmam, e Esc desiste. Quem recebe o número arredonda e aplica o limite, sem mensagem de erro.
- **Caças** (`src/view/flights.rs`): usam a mesma linguagem da esquadra, com quadrados no canto e linhas na mesa do mapa. Na mesa, cada caça é um botão com o número e uma barra de propelente ou de serviço. Segurar `5` abre quatro ordens em cruz em volta da mira, que é onde os olhos estão, e a vista para enquanto a mão escolhe.
- **Armas do painel** (`src/view/console.rs`): só a que está na mão abre, com munição, canos e modo. As outras mostram tecla, imagem, quantidade e recarga, para que cinco caibam sem apertar o texto.
- **Análise de proteção** (`src/view/analysis.rs`): armas à esquerda, a nave em raio-X à direita (`ghost.rs`). O tiro segue o cursor, e o resultado aparece embaixo da nave.
- **Ficha da nave** (`src/view/sheet.rs`): barras comparam, números detalham, na mesma linha.

`cargo test --lib kit_sheet -- --ignored` desenha armas, pictogramas e locais numa folha só, na pasta `gallery` da compilação.

## Texto

- Número ou desenho antes de frase, e cada dado uma vez por tela.
- Um aviso diz o problema e a tecla que o resolve: "Calor no limite: abra os radiadores L".
- O botão diz o que acontece ao clicar.
- Em título de coluna, a unidade vem entre parênteses: "Perfuração (mm)".
- A dica explica o que o rótulo não diz.
- Frases comuns, com sujeito e verbo. Nada de fecho de efeito, "não é X, é Y" ou listas de três por hábito.

## Do's and Don'ts

- Mostre antes de escrever: imagem, pictograma ou barra, e então o número.
- Esconda o que não tem nada a dizer, em vez de escrever que está vazio.
- Repetições somam um contador, não uma linha nova.
- Não use barra única de vida nem nada que sugira pontos de casco.
- Não pinte de verde o que está inteiro.
- Não ponha painel sobre a nave do jogador.
