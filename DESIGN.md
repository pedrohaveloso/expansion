---
name: Expansion
description: A interface é pintada como o casco da nave em uso
colors:
  coalizao-field: "#13294F"
  coalizao-lift: "#21407A"
  coalizao-deep: "#0B1933"
  coalizao-stripe: "#E3AE45"
  coalizao-pale: "#EEF2F6"
  coalizao-soft: "#AFC0DA"
  diretorio-field: "#4E1424"
  diretorio-lift: "#79253A"
  diretorio-deep: "#2F0A16"
  diretorio-stripe: "#F09A38"
  diretorio-pale: "#F8EEDA"
  diretorio-soft: "#E3BCB2"
  frente-field: "#0E3B38"
  frente-lift: "#1A5B56"
  frente-deep: "#072422"
  frente-stripe: "#E3C48B"
  frente-pale: "#F3EEDF"
  frente-soft: "#A9CFC8"
typography:
  display:
    fontFamily: "Barlow Condensed"
    fontWeight: 700
    fontSize: "52px"
  label:
    fontFamily: "Barlow Condensed"
    fontWeight: 600
    fontSize: "20px"
  body:
    fontFamily: "Barlow Semi Condensed"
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
    backgroundColor: "{colors.coalizao-stripe}"
    height: "52px"
    padding: "0 22px"
  button-plain:
    backgroundColor: "{colors.coalizao-lift}"
    textColor: "{colors.coalizao-pale}"
    height: "52px"
  button-chosen:
    backgroundColor: "{colors.coalizao-pale}"
---

# Sistema visual

O código é a fonte: tintas, letras e peças ficam em `src/view/ui.rs`. O projeto do jogo em si está em `docs/design.md`, e o que o produto é, em `PRODUCT.md`.

## Overview

Pintura de casco. Os menus são uma placa pintada com as cores da nação da nave em uso, encerrada por duas faixas, como nos cascos. A nave fica inteira ao lado, no escuro. Trocar de nave repinta tudo.

Na batalha a pintura sai de cena: as leituras ficam em placas escuras, e a cor só aparece para dizer alguma coisa.

## Colors

Cada nação tem seis tintas (`Livery`):

- **field**: a placa inteira.
- **lift**: o que se ergue dela, como botões, cartões e linhas.
- **deep**: o que afunda nela, como trilhos de medidores e naves ainda fechadas.
- **stripe**: a única faixa viva. Marca só a ação principal e o progresso.
- **pale**: texto principal e o fundo do que está escolhido.
- **soft**: texto secundário.

Os sinais valem em qualquer tela: `GOOD`, `WARN`, `BAD`, `FRIEND` e `FOE`. Sempre vêm com uma palavra, um número ou uma forma.

Os testes de `src/view/ui.rs` exigem contraste de pelo menos 4,5:1 em todas as combinações de texto e fundo.

## Typography

Barlow, desenhada a partir de placas e letreiros de estrada, em três cortes: Condensed Bold para títulos e números grandes (`title`), Condensed SemiBold para nomes e controles (`bold`) e Semi Condensed Medium para o resto (`text`). Os algarismos têm largura fixa. Nada abaixo de 18 px em 1080 linhas; `ui.rs` recusa um tamanho menor.

## Layout

A placa fica à esquerda e tem sempre a mesma largura (`PLATE_WIDTH`), a mesma margem e o botão de voltar no mesmo lugar. Só a primeira página, mais estreita, e o mapa da campanha, em tela cheia, fogem disso. O conteúdo de uma página ocupa `CONTENT`. A câmera centraliza a nave no espaço que sobra, e a ficha dela vai sempre no mesmo canto (`sheet_node`), com as ações embaixo.

A ação principal fica no pé da placa. A primeira página destaca um único próximo passo: a primeira lição, a viagem em andamento ou a carreira.

As telas são desenhadas para as medidas `MENU` e `BATTLE`, em `src/view/settings.rs`. Uma tela nova precisa caber nelas: o jogo reduz a interface para que essas medidas sempre caibam na janela.

Na batalha, o centro da tela é da nave. Os painéis ficam em duas colunas da mesma largura (`SIDE`), a `RIM` das bordas. À esquerda, o alvo em cima, o radar e as esquadrilhas embaixo. À direita, a nossa nave com o registro logo abaixo e, no pé, o último impacto. Objetivo e alertas ficam no alto, voo e armas em uma barra embaixo.

O texto dos painéis tem 18 px. Só a distância do alvo e a velocidade passam disso. O aviso no alto fica por cima de qualquer painel aberto, e o que sobraria por baixo dele some.

Os nomes sobre as naves procuram um lugar livre em volta de cada uma (`spread_out`, em `hud.rs`). O alvo escolhe primeiro, e quem fica sem lugar é contado ao lado do vizinho.

## Elevation & Depth

Sem sombras e sem brilho. A profundidade vem das três tintas: `deep`, `field` e `lift`.

## Shapes

Cantos retos e áreas cheias. Contorno só em três casos: nave que já pode ser pesquisada, arma na mão e peças da planta da nave, em que a cor do contorno é o estado.

## Components

- **Botões** (`Tone`): `Primary`, um por tela; `Plain`; `Quiet`, para listas; `Chosen`, a opção em vigor; `Danger`, para sair ou descartar.
- **Opções lado a lado**: juntas, a 2 px, com a escolhida em `pale`.
- **Pictogramas** (`src/view/glyphs.rs`): grade de 24 com um só peso de traço. Um assunto novo ganha um pictograma novo.
- **Armas** (`src/view/hulls/arsenal.rs`): cada arma e cada projétil tem modelo próprio. A imagem da interface sai do mesmo modelo que aparece na batalha.
- **Locais** (`src/view/vistas.rs`): vistas pintadas com os mesmos planetas do céu. Também servem de fundo às eras da árvore.
- **Tabuleiro** (`src/view/tree.rs`): eras em faixas, cartões de 138 px e linhas que passam por trás dos títulos. O caminho até a nave escolhida fica em `pale`.
- **Espera**: enquanto um modelo carrega, a imagem da nave ocupa o lugar dele, com uma linha em movimento. A nave anterior some na hora.
- **Carregamento** (`src/view/splash.rs`, `src/view/loading.rs`): chapa lisa em `field` com título, imagem e uma linha de progresso em `stripe`. Na abertura a imagem é a da nave em uso. Antes da batalha aparecem o lugar e as classes em campo, cada uma apagada até o modelo ficar pronto. Nenhuma frase de espera.
- **Frotas** (`src/view/muster.rs`): uma coluna por nação, com bandeira, total e lado no alto e "Adicionar nave" no pé. As linhas seguem a ordem da árvore. Acima delas ficam os modos; nos de divisão igual, o total de naves aparece entre − e +, com cinco atalhos ao lado. A lista rola dentro da coluna, com uma marca fina na borda, para que o pé da página nunca saia da tela.
- **Quantidade** (`src/view/quantity.rs`): um número entre − e +, com um traço embaixo que mostra que dá para digitar. Enter, Tab ou um clique fora confirmam, e Esc desiste. Quem recebe o número arredonda e aplica o limite, sem mensagem de erro.
- **Esquadrilhas** (`src/view/flights.rs`): só nos porta-naves, no canto inferior esquerdo. Cada linha mostra o modelo do caça, o estado de cada um e a ordem que seguem. O fundo claro marca quem recebe a próxima ordem, a esquadrilha ou um caça. A barra de armas mostra apenas a que está na mão.
- **Quadro de avarias** (`src/view/damage.rs`): cobre a nave porque foi pedido, e a batalha continua por trás. Pictograma em toda peça, nome nas que têm espaço e uma lista do que está quebrado.
- **Oficina** (`src/view/workshop.rs`): uma linha por peça, com cartões de imagem e nome. Ao lado do título fica o que faz a peça em uso ou a que está sob o cursor. As quatro pinturas ficam na linha das abas, como amostras das três cores. Passar o cursor prova a peça na nave exibida e na ficha, em que um traço branco marca o valor anterior e a diferença aparece em verde ou vermelho. Sobre uma arma, dois anéis em volta da nave (`src/view/arcs.rs`) mostram para onde ela atira: a faixa verde alarga com o número de peças que alcançam aquele lado.
- **Ordens** (`src/view/hud.rs`): em cima, as quatro ordens com a que está em vigor clara; embaixo, quem escuta, a distância e a formação, cada uma com o valor atual escrito.
- **Contato**: uma nave não identificada mantém a marca vermelha, com "Contato" e um número no lugar do nome. Abaixo de 35% de rastreio, o quadro é tracejado e apagado, e a distância vem arredondada, como em "~14 km". Daí até 70% ele é inteiro e ganha força aos poucos. O rastreio fica no painel do alvo, em uma barra que passa de vermelho a verde nos mesmos pontos em que a classe e o nome aparecem.
- **Análise de proteção** (`src/view/analysis.rs`): armas à esquerda, a nave em raio-X à direita. O tiro segue o cursor, e o resultado aparece embaixo da nave.
- **Acertos no relatório** (`src/view/chronicle.rs`): o que decidiu aparece repetido em raio-X, com a lista dos outros embaixo.
- **Ficha da nave** (`src/view/sheet.rs`): barras comparam, números detalham, na mesma linha.

`cargo test --lib kit_sheet -- --ignored` desenha armas, pictogramas e locais numa folha só, na pasta `gallery` da compilação.

## Do's and Don'ts

- Mostre antes de escrever: imagem, pictograma ou barra, e então o número.
- Um dado aparece uma vez por tela.
- Esconda o que não tem nada a dizer, em vez de escrever que está vazio.
- Repetições somam um contador, não uma linha nova.
- Não use barra única de vida nem nada que sugira pontos de casco.
- Não use a faixa viva em mais de uma ação por tela.
- Não ponha painel sobre a nave do jogador.
