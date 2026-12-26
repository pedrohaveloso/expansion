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

Barlow, desenhada a partir de placas e letreiros de estrada, em três cortes: Condensed Bold para títulos e números grandes (`title`), Condensed SemiBold para nomes e controles (`bold`) e Semi Condensed Medium para o resto (`text`). Os algarismos têm largura fixa. Nada abaixo de 14 px.

## Layout

A placa fica à esquerda, com a largura de `plate_width`, e a câmera centraliza a nave no espaço que sobra. A ficha da nave vai embaixo dela, no lado escuro.

A ação principal fica no pé da placa. A primeira página destaca um único próximo passo: a primeira lição, a viagem em andamento ou a carreira.

As telas são desenhadas para as medidas `MENU` e `BATTLE`, em `src/view/settings.rs`. Uma tela nova precisa caber nelas: o jogo reduz a interface para que essas medidas sempre caibam na janela.

Na batalha, o centro e o centro inferior são da nave: nossa nave à esquerda, o alvo e os impactos à direita, objetivo e alertas no alto, voo e armas em uma barra embaixo.

## Elevation & Depth

Sem sombras e sem brilho. A profundidade vem das três tintas: `deep`, `field` e `lift`.

## Shapes

Cantos retos e áreas cheias. Contorno só em dois casos: nave que já pode ser pesquisada e arma na mão.

## Components

- **Botões** (`Tone`): `Primary`, um por tela; `Plain`; `Quiet`, para listas; `Chosen`, a opção em vigor; `Danger`, para sair ou descartar.
- **Opções lado a lado**: juntas, a 2 px, com a escolhida em `pale`.
- **Pictogramas** (`src/view/glyphs.rs`): grade de 24 com um só peso de traço. Um assunto novo ganha um pictograma novo.
- **Armas** (`src/view/hulls/arsenal.rs`): cada míssil, railgun e canhão tem modelo próprio. A imagem da interface sai do mesmo modelo que aparece na batalha.
- **Locais** (`src/view/vistas.rs`): miniaturas pintadas com os mesmos planetas do céu.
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
