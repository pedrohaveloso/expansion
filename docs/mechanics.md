# Mecânicas

Os números vivem no código. Esta página explica as regras e aponta onde cada valor está.

## Árvores de tecnologia

Cada nação tem 55 classes: cinco linhas de dez postos, três porta-naves, nos postos VII, VIII e X, uma nave de guerra eletrônica, no V, e uma de apoio, no IV. A lista está em `fleet!`, em `src/sim/spec.rs`, e os desenhos em `src/sim/yards/`.

| Linha | O que faz bem | O que falta |
| --- | --- | --- |
| Escolta | velocidade, giro e canhões de defesa; abate mísseis | blindagem e alcance |
| Mísseis | paióis fundos e muitos tubos | combate de perto |
| Linha | um pouco de tudo | nada em especial |
| Artilharia | railguns melhores e mais munição | defesa contra mísseis |
| Assalto | blindagem e canhões pesados | velocidade |
| Porta-naves | duas esquadrilhas que lutam longe dela | combate de perto |
| Guerra eletrônica | dois interferidores | poder de fogo |
| Apoio | conserta e reabastece quem voa ao lado | armas e velocidade |

As nações resolvem os mesmos papéis de jeitos diferentes. A Coalizão põe chapa na proa e tanques em volta da espinha. O Diretório faz lâminas finas e velozes. A Frente arma o que já tinha: rebocadores, refinarias, uma tuneladora, um asteroide oco.

As classes da Coalizão levam nomes de estreitos, mares e oceanos; as do Diretório, de deusas do relevo de Vênus; as da Frente, de luas de Saturno. O prefixo do nome diz de quem é a nave: NCT, NDV, NFS, NM para cargueiros e NP para naves de passageiros.

Operações e campanha usam `ShipClass::core` nos papéis fixos. O porte (`tier`) vem do posto: I e II são leves, III a VI pesadas, VII a X capitais. Os postos IX e X são as naves gigantes, de 280 a 500 m. Só entram em batalha por escolha de quem joga, na carreira, que reúne naves do mesmo posto, e na batalha livre. Operações, sobrevivência e campanha param em `COMMON_RANKS`, o posto VIII.

### Tabuleiro

`src/lineage.rs` diz onde cada nave fica no tabuleiro da nação dela: coluna, linha, ano de entrada em serviço, história e de quais naves ela descende. Cada nação divide as doze linhas em seis eras próprias. A forma de cada tabuleiro segue o jeito da nação: a Coalizão constrói por programas, o Diretório, por doutrinas, e a Frente aproveita o que já existia.

### Pesquisa

As regras ficam em `src/career.rs`.

- Cada capitão começa com a primeira nave da Linha de cada nação.
- Uma nave abre depois que você tem qualquer uma das que levam a ela (`parents`, em `lineage.rs`). As que não descendem de nenhuma já começam abertas para pesquisa.
- Um posto custa 80, 200, 420, 750, 1.200, 1.800, 2.600, 3.600, 5.000 e 7.000 pontos, do I ao X. Os pontos são da nação da nave usada.
- Uma batalha rende por tempo, acertos, mísseis abatidos, ondas e abates. Vencer multiplica por 1,5, e postos altos rendem mais.
- Carreira, operações, sobrevivência e campanha rendem pesquisa e só aceitam naves já abertas. A batalha livre aceita qualquer uma e não rende nada. Para quem joga na sala de outra pessoa, uma batalha rende no máximo 10.000 pontos.
- Na carreira, os dois lados têm o mesmo número de naves, com no máximo um posto de diferença da sua. Metade das batalhas é até o último lado de pé; as outras pedem para escoltar dois cargueiros por 170 s, impedir a fuga de um cargueiro inimigo ou resistir a reforços por 210 s (`assign`). Às vezes os dois lados trazem uma nave de apoio ou de guerra eletrônica.

Uma batalha tem até três lados e termina quando sobra só um capaz de lutar.

## Voo

A nave guarda a velocidade que tem. O motor só empurra para a frente, então frear exige virar. Cada queima consome Δv, que não volta.

- Empuxo normal vai até o limite de cruzeiro da classe (2,3 a 11 g). Com a potência acima de 100%, vai até o limite estrutural, perto do dobro.
- Acima de 6 g o esforço da tripulação sobe; abaixo, desce. Passando de 100%, pessoas se ferem e o motor é limitado a 2 g quando elas apagam.
- O motor só queima depois que o nariz chega à direção pedida: a nave corta, vira e então acelera.
- O giro respeita a tripulação: a ponta da nave puxa por volta de 6,5 g no giro sustentado e 5 g ao começar ou parar. Por isso uma nave de 28 m gira muito mais rápido que uma de 200 m. A agilidade de cada nação ajusta o valor (`turn_rate` e `turn_acceleration`, em `yards/mod.rs`).
- Quem gira a nave são os propulsores de manobra. Eles disparam para começar a virada e de novo, do outro lado, para pará-la. Destruídos, a nave vira devagar.
- Os mesmos propulsores dão de 0,7 a 4,6 g de lado e servem para sair da linha de tiro.
- A nave com torres rola sozinha para dar linha de tiro a elas. A câmera não acompanha.

Valores por classe: `src/sim/yards/`. Os multiplicadores de motor, propulsores e propelente que valem para todas ficam no começo de `yards/mod.rs`. Regras: `src/sim/ship.rs`.

### Pilotagem

`src/sim/navigation.rs` transforma um pedido em rumo, potência e propulsores, dentro dos mesmos limites físicos de quem pilota na mão. Em Configurações há três jeitos:

- **Estabilizada** (padrão): com `W`, os propulsores empurram para onde você olha enquanto o nariz ainda gira, e vão gastando a deriva lateral. Ao soltar, a velocidade para a frente continua e a de lado morre em alguns segundos. Virar em alta velocidade ainda leva tempo, porque a inércia é a mesma.
- **Assistida**: o próprio motor vira para anular a deriva. Com 100% de potência, a velocidade se estabiliza em 420 m/s; com 50%, em 210.
- **Inércia pura**: `W` é só motor para a frente, e a deriva é problema seu.

Nos três:

- `X` vira a popa para o movimento e queima até parar. A interface mostra a distância que falta.
- `E` e o mapa mandam a nave a um ponto. Ela acelera, vira na hora certa, freia e chega parada, desviando de asteroides. A viagem termina a 120 m do destino.

Parada e velocidade são medidas em relação ao campo de batalha.

## Dano

Não há pontos de vida do casco. Cada projétil é um raio (`src/sim/damage.rs`):

1. A blindagem gasta penetração conforme a espessura e o ângulo. Tiro rasante de baixa penetração ricocheteia.
2. Dentro do casco, cada módulo no caminho recebe dano e freia o projétil.
3. Estilhaços saem em cone atrás da blindagem e dos módulos atingidos.
4. O tiro atinge a parte das pessoas do compartimento que cabe no volume que ele varre. Na trajetória principal elas morrem; estilhaços ferem ou matam.
5. Se sobrar penetração, o projétil sai pelo outro lado.

### Furos

A chapa lembra onde foi atingida (`Hole`, em `src/sim/ship.rs`). Um tiro de railgun ou um míssil tira até 85% da proteção no centro de um círculo de cerca de 3 m, e o efeito diminui até a borda. Um tiro de canhão tira 5%, então uma rajada longa no mesmo lugar abre caminho. Dois tiros próximos viram um furo só, mais fundo. Cada nave guarda os 72 furos mais recentes.

### Onde o tiro mata

Não há limite de dano por tiro nem sorteio de morte súbita sem motivo. O que decide é por onde passa o projétil de railgun ou o jato de um míssil:

- pelo núcleo do reator (24% centrais do volume): a nave explode na hora;
- pelo vaso de contenção em volta (até 46%): começa a falha de contenção, com 14 s para ejetar com `B`;
- pela borda do reator: dano comum;
- por um paiol carregado: a chance de detonar cresce com o caminho percorrido dentro dele e com a carga. Um paiol vazio não explode.

Nas naves com mais de 250 m há espaço para separar o que explode. A chance de um paiol levar a nave junto (`ShipSpec::exposure`) cai com a distância entre os mísseis e com a parte da carga que está naquele paiol. O núcleo do reator para de crescer em reatores de 20 m, e um compartimento maior que isso precisa de mais dano para ser destruído (`ShipSpec::toughness`).

Projéteis de canhão e estilhaços não têm energia para isso; eles só danificam módulos aos poucos. Atirar de frente, através do escudo de proa, ou de lado, direto no reator, dá resultados bem diferentes.

Estados de um módulo: operante, danificado (65% do rendimento), crítico (30%) e destruído. Os externos (canhões, radiadores, sensores, propulsores, motor) não têm conserto depois de destruídos. Os internos voltam até um estado precário se houver engenheiros vivos.

| Módulo perdido | Consequência |
| --- | --- |
| Reator | por desgaste, 60% de chance de falha de contenção: 14 s para ejetar com `B` ou a nave explode. Sem reator, restam 150 s de bateria, sem motor nem railgun |
| Motor | a nave perde a parte do empuxo que vinha dele, proporcional ao tamanho da boca. Os outros motores continuam empurrando |
| Suporte de vida | a cabine não mantém pressão, e a tripulação demora quatro vezes mais para se recuperar do esforço |
| Railguns, canhões, tubos e armas especiais | cada peça destruída para de atirar; as outras continuam |
| Paiol | perde os mísseis guardados; quanto mais cheio, maior a chance de explodir a nave |
| Tanque | vaza o propelente que havia nele; os outros tanques guardam a parte deles |
| Ponte | sem leme até outra equipe assumir |
| Sensores | canhões e railgun perdem precisão |
| Radiadores | o calor acumula |
| Controle de avarias | reparos e combate a incêndio mais lentos |
| Hangar | não lança nem recolhe esquadrilhas; com um dos hangares inteiro, só as portas dele funcionam |

O teste `whatever_is_destroyed_stops_working` destrói cada tipo de peça e confere que ela parou.

A nave mostra o que perdeu (`src/view/ruins.rs`). Canhões, armas especiais e radiadores são arrancados: no lugar fica um toco queimado, e o resto sai girando. Um motor destruído perde a chama e tem a boca rasgada. A railgun é a única arma que a tripulação conserta, por isso continua no lugar, queimada e com o cano caído, até voltar a funcionar. Peças em estado crítico soltam faíscas.

Partes do casco que não se tocam são ligadas por passarelas (`src/sim/passages.rs`). Quem vai de uma peça a outra passa por dentro dos compartimentos e das passarelas.

Uma nave sai de combate quando explode, quando tem menos gente que a tripulação mínima ou quando perde motor, railguns e mísseis.

## Início da batalha

As railguns e os mísseis de todos ficam travados por 12 s, e reforços chegam com 6 s de trava. Os canhões de defesa funcionam desde o começo. A tripulação inimiga ainda erra mais nos primeiros 40 s, enquanto acerta a solução de tiro.

Medidas de 2026-12-29 com as naves dos postos IX e X, só entre si: um duelo dura em média 86 s, e a maioria vence entre 30% e 70%. Devana (14%) e Thiazzi (21%) ficam abaixo, como outras naves de canhão fixo, que o computador aproveita mal.

## Destruição

Quando a nave explode, o casco é cortado em 9 a 26 pedaços irregulares, com conveses, vigas e máquinas à mostra. Os pedaços partem do módulo que falhou: uma explosão de reator espalha a popa, e um paiol na proa arranca a frente. Isso é só visual e não muda a simulação. Uma nave destruída não para tiros nem mísseis: eles passam pelo lugar onde ela estava (`Ship::is_solid`). O fogo sai dos pedaços e vai diminuindo até eles sumirem, 75 s depois.

## Depois de perder a nave

A batalha continua, e quem ficou sem nave assiste. Pode acompanhar qualquer nave aliada que ainda lute, com o som de dentro dela, ou voar com a câmera livre, que só ouve o que acontece por perto. Não há como dar ordens nem influir no resultado.

## Tripulação

Cada nave leva a quantidade de gente de uma nave de guerra do mesmo tamanho (`COMPLEMENT`, em `src/sim/crew.rs`):

| Comprimento | 28 m | 46 m | 102 m | 152 m | 200 m | 282 m | 376 m | 500 m |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Pessoas | 5 | 16 | 32 | 70 | 430 | 1.080 | 1.400 | 2.250 |

Porta-naves levam 20% a mais, naves de assalto, 10% a mais, e naves de mísseis, 10% a menos. Cargueiros têm um quarto disso, e caças, duas pessoas.

As pessoas são contadas por setor e compartimento (`Squad`): aptas, feridas e mortas. Um ferido vale meia pessoa. Pilotos ficam na ponte e na engenharia, artilheiros, nos paióis, na ponte e nos alojamentos, engenheiros, na engenharia, no reator e nos hangares, e operadores de sensores, na ponte e nos alojamentos.

- **Rendimento.** Artilheiros afetam recarga e precisão, operadores, o alcance dos sensores. O rendimento de um setor é `1 - (perda)^1,4`: 5% de baixas quase não aparecem, e metade custa 38%.
- **Tripulação mínima.** Com menos de 25% das pessoas em uma nave pequena, ou 15% em uma grande, ninguém consegue operar a nave, e ela fica à deriva.
- **Consertos.** Engenheiros andam em equipes: 2 em uma corveta e até 15 na maior nave. Uma equipe com menos gente trabalha mais devagar. Quem está fora do posto pode ser atingido no caminho.
- **Compartimento destruído.** Quando uma peça quebra, até 30% de quem trabalha nela é atingido, na proporção do estrago, e metade dessas pessoas morre.
- **Leme.** Se todos os pilotos morrem, outra equipe assume depois de 7 s.
- **Oficiais.** Cada nave tem quatro oficiais com nome, ou seis a partir de 40 pessoas. Eles correm o mesmo risco do setor em que estão.

A cabine começa em vácuo, com a tripulação de traje: nada pega fogo. Pressurizar com `K` acelera os reparos, mas abre a porta para incêndios.

## Propelente

As regras ficam em `src/sim/fuel.rs`. Cada tanque guarda uma parte do Δv, na proporção do volume. Abaixo de 70% de integridade ele vaza, até 0,8% da carga da nave por segundo, e o conserto fecha o furo sem devolver o que saiu. Os engenheiros cuidam de um tanque que vaza logo depois do reator.

Uma nave que ficou sem nada recupera até 5% da carga em 120 s, de linhas e água de bordo. Isso exige o reator ligado, um tanque sem vazamento e o motor parado. O motor só volta quando ela junta 2%, cerca de 48 s. Os caças não têm tanque e não recuperam nada.

## Calor

Reator, motor e railgun geram calor, e só os radiadores o jogam fora. Um tiro esquenta menos uma nave de mais de 220 m, que tem mais massa para absorver o calor (`ShipSpec::warming`). Abertos, eles podem ser atingidos. Recolhidos com `L`, ficam protegidos e a nave esquenta. Acima de 100%, o reator corta a potência pela metade e começa a se danificar.

### Tanque de calor

Quem leva o tanque na baia de serviço segura `7` para despejar nele o calor da nave, mesmo com os radiadores fechados. Ele guarda o equivalente a 65% e, depois de cheio, só esvazia aos poucos, quando a nave está abaixo de 45% e com os radiadores abertos.

## Energia

`I` muda o que o reator alimenta primeiro (`Power`, em `src/sim/ship.rs`):

| Perfil | Empuxo | Recarga da railgun | Propulsores e laser |
| --- | --- | --- | --- |
| Igual | 100% | 100% | 100% |
| Motor | 118% | 72% | 90% |
| Armas | 85% | 130% | 85% |
| Defesa | 92% | 75% | 128% |

Os capitães automáticos usam a mesma chave: defesa com um míssil perto, motor para se aproximar ou fugir, armas quando têm um tiro. Os recrutas não mexem nela.

## Sensores

Uma nave inimiga nunca some, mas de longe é só um contato numerado (`src/sim/sense.rs`). Cada lado tem um rastreio de cada nave inimiga, de 0 a 100%:

- **O que denuncia uma nave:** tamanho, motor ligado, calor com os radiadores abertos e interferidor ligado. Um cruzador acelerando aparece ao dobro da distância de um à deriva.
- **O que ajuda a ver:** sensores inteiros, operadores nos postos e distância. As naves de escolta veem 15% mais longe, e os caças, metade.
- **O que atrapalha:** uma rocha no caminho, um interferidor ou uma isca ativa.

Com 35% dá para dizer a classe, e com 70%, o nome e as peças quebradas. O que se descobriu não se esquece, mas o rastreio cai. Um tiro contra um alvo mal rastreado sai até 2,6 vezes mais espalhado, e as iscas comuns enganam até 70% mais mísseis de quem não sabe bem o que vê. Os capitães automáticos também esperam chegar mais perto.

Nas lições, no campo de tiro e contra recrutas, tudo é revelado desde o começo.

## Oficina

Cada nave pode trocar seis coisas, sem custo de pesquisa (`src/sim/fit.rs`). Toda escolha tem uma contrapartida, quase sempre o peso: a massa muda a aceleração, o giro e o Δv, e a nave também fica até 24% mais leve conforme gasta propelente.

- **Railgun:** a de fábrica, a um tamanho acima e a um abaixo, da mesma nação. Quem tem uma railgun própria troca pela comum do seu porte ou pelas vizinhas dela. Uma arma maior demora mais para recarregar e leva menos projéteis.
- **Canhões de defesa:** os da nação. Quem sai de fábrica com um canhão de poucas naves pode voltar aos comuns.
- **Arma especial:** pode ser trocada por um interferidor, por um canhão de bobinas ou pelos canhões de defesa que ela substituiu. Um lançador de minas só pode voltar a ser canhão.
- **Casco**

| Casco | Espessura | Peso | Contra o quê |
| --- | --- | --- | --- |
| Chapa | 100% | 100% | de fábrica |
| Placas extras | 135% | 135% | tudo |
| Camadas com vão | 72% | 80% | resiste 90% mais a railgun, 75% mais a míssil e 40% mais a foguete; os furos são 70% maiores e mais fundos |
| Carbono | 85% | 62% | laser causa 35% do dano |

- **Radiadores**

| Radiador | Esfria | Sente de um acerto | Observação |
| --- | --- | --- | --- |
| Painéis | 100% | 100% | de fábrica |
| Painéis blindados | 78% | 40% | mais de três vezes mais pesados |
| Radiador de gotas | 112% | 25% | 12% de chance de um acerto quebrar o emissor |

- **Baia de serviço:** tanque de calor, iscas ativas, oficina a bordo (consertos 40% mais rápidos), mais iscas (60%) ou vazia, sem peso.

A **pintura** é a única escolha sem efeito na batalha: quatro por nação (`coated`, em `src/view/hulls.rs`).

As peças aparecem no modelo da nave (`src/view/hulls/trim.rs`), e a torre do canhão tem a forma da linha a que a nave pertence. O botão "Testar" abre um campo de tiro com três naves inimigas que não atiram.

## Armas

Cada nação tem seu arsenal, e cada classe escolhe um item de cada tipo. As tabelas ficam em `src/sim/arms.rs`.

Vinte e quatro naves dos postos VI a VIII, oito por nação, têm também uma arma que só elas levam: nove railguns, seis mísseis e nove armas especiais. A lista fica em `src/sim/signature.rs`, e o teste `every_weapon_of_one_ship_has_that_ship_and_no_other` confere que nenhuma se repete. Ela já vem montada, e a arma comum que ocuparia o lugar continua na Oficina.

### Mísseis

O alcance é contra um alvo parado em relação à nave que atira. Se ele foge, diminui; se vem ao encontro, aumenta.

| Míssil | Nação | Alcance | Perfura | Para que serve |
| --- | --- | --- | --- | --- |
| Brisa | Coalizão | 14 km | 420 mm | curto alcance, leve |
| Minuano | Coalizão | 25 km | 520 mm | uso geral |
| Mistral | Coalizão | 63 km | 500 mm | longo alcance |
| Siroco | Coalizão | 34 km | 950 mm | pesado, contra naves grandes |
| Zonda | Coalizão | 38 km | 560 mm | buscador que ignora iscas |
| Harmatã | Coalizão | 57 km | 620 mm | longo alcance, abre em 4 ogivas |
| Naja | Diretório | 10 km | 380 mm | curto alcance, muito ágil |
| Urutu | Diretório | 20 km | 470 mm | uso geral, rápido |
| Áspide | Diretório | 20 km | 540 mm | o mais rápido, pouco tempo de reação |
| Serpe | Diretório | 28 km | 500 mm | furtivo, detectado tarde |
| Basilisco | Diretório | 55 km | 680 mm | longo alcance e veloz |
| Surucucu | Diretório | 42 km | 1.100 mm | perfurante, contra couraçados |
| Rebite | Frente | 11 km | 340 mm | pequeno e numeroso |
| Arpão | Frente | 28 km | 500 mm | uso geral, resistente |
| Broca | Frente | 25 km | 1.250 mm | fura qualquer blindagem |
| Marreta | Frente | 36 km | 700 mm | lento, enorme, difícil de abater |
| Cascalho | Frente | 35 km | 520 mm | abre em 6 para saturar a defesa |
| Picareta | Frente | 70 km | 560 mm | o de maior alcance |

Os que só uma nave leva:

| Míssil | Nação | Nave | Alcance | Perfura | Para que serve |
| --- | --- | --- | --- | --- | --- |
| Tufão | Coalizão | Pacífico | 56 km | 520 mm | abre em 7 Brisas |
| Calmaria | Coalizão | Sargaço | 56 km | 720 mm | lento e detectado só no fim |
| Quimera | Diretório | Lada | 47 km | 700 mm | abre em 3 Áspides, já em alta velocidade |
| Jararaca | Diretório | Fortuna | 35 km | 600 mm | ziguezagueia para escapar dos canhões |
| Avalanche | Frente | Fenrir | 45 km | 340 mm | abre em 10 Rebites |
| Bate-estaca | Frente | Ymir | 39 km | 1.700 mm | aguenta os canhões e fura qualquer chapa |

- O míssil usa navegação proporcional e serpenteia na aproximação final. Quando a bateria acaba, ele se autodestrói.
- Harmatã, Cascalho, Tufão, Quimera e Avalanche abrem em vários mísseis menores a 5 km do alvo.
- O Serpe, o Surucucu e o Calmaria são detectados mais tarde, então os canhões têm menos tempo.
- Iscas têm 42% de chance de desviar cada míssil a menos de 12 km. Acima de 95 m de comprimento a chance diminui, até 23% nas maiores naves, porque é mais difícil se parecer com uma isca. Alguns buscadores também a reduzem.
- A quantidade de iscas cresce com o comprimento: de 9 a 13 nas corvetas, 32 em um couraçado e 40 na maior nave-mãe. Escoltas e porta-naves levam 25% a mais.

A régua embaixo da planta do alvo mostra se o míssil chega: cheia até onde acerta mesmo que o alvo fuja, tracejada até o máximo se ele não fugir, e o pino é o alvo. O mapa mostra os mesmos limites em círculos. Capitães veteranos só atiram na parte cheia, e os das naves de mísseis lançam salvas bem mais seguidas que os outros.

#### Voo

`8` escolhe como os próximos mísseis voam (`Course`, em `src/sim/ordnance.rs`):

- **direto:** o caminho mais curto;
- **leque:** cada um sai por um lado, e todos chegam de direções diferentes, o que divide os canhões do alvo;
- **silencioso:** acelera por 2,6 s, desliga o motor e só acende a 6,5 km do alvo. Até lá é notado a 40% da distância normal, mas chega mais devagar.

#### Interceptadores

Terral, Caninana e Tacha só servem contra outros mísseis. Saem sozinhos dos tubos, um para cada míssil que chega, e acertam 80% das vezes em que passam perto. Sem ameaça própria e com mais de um a bordo, a nave também responde aos mísseis que vão contra uma aliada a menos de 6 km (`to_intercept`, em `src/sim/ordnance.rs`). Obedecem à tecla `R`: em "cessar", ficam a bordo. Ocupam o mesmo paiol dos outros, e a quantidade se escolhe em "Paiol", na Oficina.

#### Iscas ativas

Quem leva esta peça na baia tem duas, soltas com `7`. É um drone que voa por 30 s com a assinatura da nave: atrai parte dos mísseis que já vêm, divide os que forem lançados depois e, enquanto está por perto, limita o rastreio da nave a 45%.

### Railguns

| Railgun | Nação | Velocidade | Perfura | Dano | Característica |
| --- | --- | --- | --- | --- | --- |
| Aldeia 90 mm | Coalizão | 13,0 km/s | 780 mm | 23 | leve |
| Forte 120 mm | Coalizão | 14,0 km/s | 950 mm | 27 | uso geral |
| Bastião 155 mm | Coalizão | 13,0 km/s | 1.350 mm | 40 | pesada |
| Cidadela 240 mm | Coalizão | 11,5 km/s | 2.000 mm | 62 | lenta, atravessa tudo |
| Agulha 60 mm | Diretório | 17,5 km/s | 760 mm | 20 | leve e veloz |
| Florete 75 mm | Diretório | 19,0 km/s | 960 mm | 25 | precisa |
| Estoque 95 mm | Diretório | 21,0 km/s | 1.250 mm | 32 | longa distância |
| Rapieira 110 mm | Diretório | 26,0 km/s | 1.600 mm | 40 | a mais veloz, quase sem desvio |
| Pua 130 mm | Frente | 10,5 km/s | 720 mm | 30 | lenta e barata |
| Malho 170 mm | Frente | 11,0 km/s | 900 mm | 40 | muito dano por dentro |
| Britadeira | Frente | 9,5 km/s | 480 mm | 13 | cartucho de 9 projéteis, de perto |
| Bigorna 280 mm | Frente | 12,0 km/s | 1.500 mm | 74 | o maior calibre comum |

As que só uma nave leva:

| Railgun | Nação | Nave | Velocidade | Perfura | Dano | Característica |
| --- | --- | --- | --- | --- | --- | --- |
| Meridiano 330 mm | Coalizão | Austral | 10,0 km/s | 2.700 mm | 88 | a que mais perfura, e a que mais demora |
| Monção 90 mm | Coalizão | Índico | 15,0 km/s | 840 mm | 17 | cadência altíssima |
| Tridente 95 mm | Coalizão | Caribe | 13,5 km/s | 1.000 mm | 3 × 17 | três projéteis juntos |
| Alabarda 130 mm | Diretório | Afrodite | 34,0 km/s | 1.900 mm | 42 | o projétil mais veloz |
| Leque 45 mm | Diretório | Sekhmet | 20,0 km/s | 760 mm | 5 × 9,5 | cinco agulhas quase no mesmo ponto |
| Sabre 90 mm | Diretório | Ovda | 24,0 km/s | 1.250 mm | 2 × 25 | dois projéteis lado a lado |
| Mó 400 mm | Frente | Fornjot | 9,5 km/s | 1.650 mm | 115 | o maior estrago por dentro |
| Saraiva | Frente | Skathi | 13,0 km/s | 880 mm | 16 × 11,5 | nuvem de 16 projéteis, de perto |
| Arrastão 160 mm | Frente | Aegir | 10,5 km/s | 1.100 mm | 4 × 30 | quatro projéteis pesados |

### Canhões

| Canhão | Nação | Velocidade | Cadência | Perfura | Alcance contra naves | Característica |
| --- | --- | --- | --- | --- | --- | --- |
| Guarda 40 mm | Coalizão | 2,4 km/s | 24/s | 62 mm | 4,2 km | uso geral |
| Sentinela 30 mm | Coalizão | 2,6 km/s | 40/s | 48 mm | 4,2 km | cadência alta contra mísseis |
| Baluarte 76 mm | Coalizão | 2,3 km/s | 9/s | 125 mm | 6,2 km | contra naves, de longe |
| Vespa 25 mm | Diretório | 2,9 km/s | 26/s | 50 mm | 4,4 km | precisa e ágil |
| Libélula 27 mm | Diretório | 3,5 km/s | 36/s | 58 mm | 5,0 km | alcança o míssil mais longe |
| Vespão 50 mm | Diretório | 3,3 km/s | 11/s | 110 mm | 6,0 km | contra naves, com precisão |
| Prego 45 mm | Frente | 2,2 km/s | 22/s | 66 mm | 3,9 km | simples e robusto |
| Lixa 60 mm | Frente | 2,1 km/s | 15/s | 40 mm | 3,6 km | granadas que explodem perto do míssil |
| Marrão 105 mm | Frente | 1,9 km/s | 6/s | 190 mm | 5,2 km | curto, pesado, demolidor |
| Vigia 35 mm | Coalizão | 2,9 km/s | 30/s | 44 mm | 4,0 km | explode perto do míssil; Sunda, Tasmânia, Ormuz e Sargaço |
| Muralha 57 mm | Coalizão | 2,5 km/s | 13/s | 100 mm | 5,6 km | defesa e ataque; Atlântico, Barents, Ross e Mediterrâneo |
| Mariposa 22 mm | Diretório | 3,7 km/s | 46/s | 40 mm | 4,6 km | a torre mais ágil; Aino, Atalanta, Fortuna e Juno |
| Ferrão 65 mm | Diretório | 3,6 km/s | 7/s | 145 mm | 6,8 km | o de maior alcance; Ishtar, Ovda, Atla e Nike |
| Ralador 80 mm | Frente | 2,0 km/s | 10/s | 46 mm | 3,5 km | nuvem larga contra salvas; Jano, Epimeteu, Fenrir e Hyrrokkin |
| Martelete 130 mm | Frente | 1,8 km/s | 4/s | 230 mm | 5,0 km | o que mais perfura; Titã, Surtur, Thrymr e Aegir |

Os seis últimos só existem nas naves citadas e já saem de fábrica com elas.

### Armas especiais

Setenta e cinco classes trocam um a quatro canhões de defesa por uma arma especial, disparada com `4` (`src/sim/special.rs`). A tabela `special`, em `yards/mod.rs`, diz qual arma vai em cada nave. Nove delas têm uma que é só sua.

| Arma | Nação | Como funciona |
| --- | --- | --- |
| Farol 2 MW, Prisma 3 MW, Maçarico 5 MW | uma por nação | Laser. Queima sozinho os mísseis que chegam e, com o gatilho, castiga o que está fora do casco do alvo: sensores, canhões, radiadores. Não gasta munição, mas esquenta a nave e desliga perto do limite. |
| Trovão 203 mm, Clava 155 mm, Pilão 280 mm | uma por nação | Obuseiro. A granada explode ao lado do alvo e espalha estilhaços, que atingem o que está do lado de fora. |
| Granizo 122 mm, Enxame 90 mm, Chuvisco 140 mm | uma por nação | Foguetes sem guiagem. O casulo esvazia uma salva inteira de 6, 8 ou 10. |
| Ouriço, Caravela, Abrolho | uma por nação | Minas. Ficam paradas por até 4 minutos e perseguem o primeiro inimigo que se aproximar. |
| Estática, Véu, Chiado | uma por nação | Interferidor. Um clique liga, outro desliga. Corta os sensores de quem está em um cone de 34° na direção do alvo, tanto mais quanto mais perto. Esquenta a nave e a denuncia para todos. Várias naves espalhadas ainda enxergam umas pelas outras. |
| Balestra 240 mm, Virote 180 mm, Aríete 320 mm | uma por nação | Canhão de bobinas, só pela Oficina. Dispara um projétil guiado, detalhado abaixo. |

As que só uma nave leva:

| Arma | Nave | Como funciona |
| --- | --- | --- |
| Alvorada 6 MW | Tasmânia | Laser que derruba vários mísseis antes que cheguem, a até 8,8 km. |
| Vésper 7 MW | Ishtar | O laser de maior alcance, 12,5 km. |
| Forja 12 MW | Titã | Laser de 3,6 km, que de perto corta até o casco. |
| Geleira 380 mm | Barents | Obuseiro. Uma granada arranca o que está fora do casco. |
| Vulcão 450 mm | Surtur | Obuseiro que explode mais longe do alvo e cobre a nave de estilhaços. |
| Revoada 70 mm | Atalanta | Casulo de 16 foguetes leves. |
| Pregueiro 220 mm | Epimeteu | Cinco foguetes pesados por salva. |
| Catapulta 400 mm | Atlântico | Canhão de bobinas para furar couraçados. |
| Falange 120 mm | Atla | Canhão de bobinas de cadência alta. |

O projétil do canhão de bobinas voa a cerca de um quinto da velocidade do da railgun e corrige o rumo com jatos de gás. A cada passo ele calcula por quanto passaria longe do alvo e empurra para o lado, com no máximo 130 m/s², até gastar a reserva da tabela (`guide`, em `src/sim/special.rs`). Uma queima longa em linha reta não basta para escapar, mas trocar de direção várias vezes esgota o gás. Um interferidor apontado para a nave que atirou enfraquece as correções. Blindagem espaçada resiste 40% mais a ele.

| Canhão | Velocidade | Penetração | Dano | Recarga | Correção | Munição |
| --- | --- | --- | --- | --- | --- | --- |
| Balestra 240 mm | 3,0 km/s | 700 mm | 24 | 9 s | 420 m/s | 20 |
| Virote 180 mm | 3,8 km/s | 560 mm | 18 | 7 s | 520 m/s | 26 |
| Aríete 320 mm | 2,4 km/s | 980 mm | 36 | 12 s | 330 m/s | 14 |
| Catapulta 400 mm | 2,7 km/s | 1.400 mm | 30 | 24 s | 200 m/s | 12 |
| Falange 120 mm | 4,6 km/s | 330 mm | 6,5 | 6,2 s | 700 m/s | 40 |

Com a arma especial na mão, um círculo mostra onde ela precisa apontar para acertar o alvo e quantos segundos o tiro leva. O círculo fica amarelo quando o alvo está longe demais, e cinza quando nenhuma peça consegue apontar para lá. Basta olhar perto do alvo ou do círculo para a direção de tiro acertar a mira. A railgun tem um círculo igual.

Cada torre alcança cerca de 105° a partir do seu eixo, e o casco tapa parte disso. A nave rola sozinha para dar ângulo à arma que está na mão. Assim toda arma especial alcança qualquer direção a até 60° da proa, como confere o teste `rolling_is_enough_to_point_any_special_weapon_ahead`. A railgun não alcança o que está atrás da nave. Os canhões de defesa cobrem quase tudo em volta e começam a batalha em fogo livre.

### Munição

Cada classe aceita uma lista curta de mísseis e projéteis, escolhida nave por nave em `options`, em `src/sim/stores.rs`. O paiol tem um volume fixo, então levar mais de um tipo significa levar menos do outro. A nave sai do estaleiro com uma mistura padrão, e a aba "Munição" da Oficina muda essa mistura.

| Projétil de railgun | Efeito |
| --- | --- |
| Dardo | referência para os outros |
| Lança | fura 40% mais e causa 28% menos dano |
| Estilhaçante | fura 40% menos, causa 35% mais dano e solta o dobro de estilhaços lá dentro |
| Incendiário | fura 18% menos, causa 15% menos dano e tem 55% de chance de incendiar cada compartimento que atravessa |

A fita dos canhões automáticos também se escolhe. A de proximidade derruba mísseis com mais facilidade e quase não fere naves. A de tungstênio faz o contrário, e a mista fica no meio.

Na batalha, apertar de novo a tecla da arma que já está na mão troca a munição.

As naves com railgun fixa na proa se viram para atirar; as outras têm torres. Nenhuma arma atira através da própria nave: quando o casco está na frente, ela espera (`ShipSpec::is_in_the_way`), e um teste percorre todas as armas de todas as classes conferindo isso contra o modelo.

## Porta-naves

Cada um leva de 6 a 16 caças, divididos nas esquadrilhas Alfa e Bravo (`src/sim/hangar.rs`). O capitão decide o que cada uma faz. Tocar `5` troca quem ouve: todos, Alfa ou Bravo. Segurar `5` abre quatro ordens em volta da mira, e mover o mouse para uma delas e soltar dá a ordem (`Errand`, em `src/view/camera.rs`):

- **atacar** o alvo ou, sem alvo, o inimigo mais próximo;
- **proteger** o porta-naves;
- **patrulhar** um ponto 5 km à frente da vista: eles vão até lá e lutam com quem chegar perto (`Sortie::Patrol`);
- **voltar** ao hangar.

Com os caças na mão, um clique manda contra a inimiga que está na mira ou proteger a aliada. No mapa, a mesa lista as duas esquadrilhas e cada caça, e um clique em um lugar vazio manda patrulhar ali.

Um caça sai por cada porta aberta a cada 0,9 s, então uma ordem a todos esvazia o hangar em poucos segundos.

Com `6`, a ordem vale só para um caça, que passa a segui-la mesmo que a esquadrilha receba outra (`Battle::duty`). Uma ordem à esquadrilha inteira apaga as individuais. `U` recolhe a esquadrilha ou o caça escolhido, e `O` põe a câmera nele. Enquanto isso a nave segue o rumo em que estava e não atira.

- Cada esquadrilha tem um tipo de caça, escolhido no paiol da Oficina. A escolha padrão é Alfa de ataque e Bravo interceptadora. Só entram caças da nação do porta-naves (`Loadout::fits`).
- Os caças seguem as mesmas regras das outras naves: têm massa, propelente, munição e dois tripulantes.
- Eles saem e voltam pelas portas do hangar. A até 60 m de uma porta aberta, um braço os puxa para dentro (`Ship::door_near`).
- Sem munição, com pouco propelente ou avariados, voltam sozinhos. No hangar são rearmados e consertados em 14 s, ou mais se estiverem quebrados. Uma interceptadora continua lutando sem mísseis enquanto tiver munição de canhão.
- Quando o alvo sai de combate, a esquadrilha passa ao inimigo mais próximo. Se não resta nenhum, volta.
- Os abates contam para o porta-naves. Os caças que estão no hangar se perdem com ele.
- Um lado que só tem caças perdeu a batalha.

| Caça | Nação | Papel | Armas |
| --- | --- | --- | --- |
| Petrel | Coalizão | ataque | 4 mísseis Brisa, dois casulos de foguetes e um canhão |
| Andorinha | Coalizão | interceptadora | 2 Brisa e dois canhões |
| Albatroz | Coalizão | bombardeira | 2 Siroco e um canhão |
| Harpia | Diretório | ataque | 6 Naja e um canhão |
| Sílfide | Diretório | interceptadora | 2 Naja e dois canhões |
| Erínia | Diretório | bombardeira | 2 Surucucu e um canhão |
| Carrapato | Frente | ataque | 4 Rebite, dois casulos de foguetes e um canhão |
| Marimbondo | Frente | interceptadora | 2 Rebite e dois canhões |
| Besouro | Frente | bombardeira | 2 Marreta e um canhão |

As interceptadoras são as mais rápidas e lutam a menos de 1 km. As bombardeiras são lentas e levam os mísseis pesados da nação.

## Lugares

Cada lugar tem céu, luz e obstáculos próprios (`Place`, em `src/sim/field.rs`; o céu em `src/view/sky.rs`).

| Lugar | Obstáculos |
| --- | --- |
| Saturno, Vênus, Lua, Marte, Júpiter | asteroides, em quantidade e tamanho diferentes |
| Anéis | disco denso de blocos de gelo; por cima e por baixo o caminho é livre |
| Terra | esferas de um parque de tanques em órbita |
| Cinturão | o dobro de asteroides, sem planeta |
| Cemitério | montes de destroços, com pouca luz, perto de Netuno |
| Cometa | um núcleo de gelo de 5 km de diâmetro e a cauda atrás |

## Esquadra

As ordens (`src/sim/ai.rs`) valem para todas as naves da esquadra ou só para as escolhidas. `F4` passa por elas uma a uma, e no mapa (`M`) um clique escolhe uma nave e `Shift` soma outra:

- `F5` a `F8`: lutar livre, atacar o alvo, cobrir a sua nave, recuar;
- no mapa, com alguém escolhido: um clique em uma inimiga manda atacá-la, e em um lugar vazio, ir até lá. Quem chega continua lutando dali;
- `F3`: a distância em que lutam, a normal da nave, 55% dela ou 170%;
- `F2`: a formação em torno da sua nave. Em **coluna**, uma atrás da outra, só a primeira fica diante dos canhões. No **muro**, lado a lado, todas atiram. Na **cortina antimíssil**, elas ficam 1,5 km à frente, entre você e os mísseis. A formação aponta para o seu alvo e só vale para quem está livre ou atacando.

Ordens que citam naves que não existem ou de outro lado, ou um lugar a mais de mil quilômetros, são recusadas (`Battle::allows`).

### Naves de apoio

Quem voa a menos de 2,5 km de uma nave de apoio, e quase na mesma velocidade, conserta 60% mais rápido e recebe a cada 12 s um míssil, um interceptador, uma isca e um pouco de projéteis e propelente (`src/sim/train.rs`). Na campanha, uma nave de apoio na esquadra quase triplica o que a tripulação conserta entre as paradas: 35% em vez de 12%.

### Civis e estações

- **Petroleiro:** um tiro que atravessa um tanque costuma explodir a carga, e um tanque destruído sempre explode. Os estilhaços atingem tudo a até 1,8 km, tanto mais quanto mais perto.
- **Nave de passageiros:** é neutra (`NEUTRAL`). Ninguém mira nela, mas os tiros não sabem disso.
- **Estação modular:** quatro braços, cada um com paiol, radiador e duas torres.

### Ogiva dirigida

A Aurora só existe na operação "Uma só ogiva". Ela detona a 4 km do alvo e atinge na mesma hora tudo o que estiver em um cone de 23° à frente dela, até 9 km, amigo ou inimigo. A força cai com o quadrado da distância, e uma rocha no caminho protege quem está atrás.

## Terreno e colisões

Asteroides param tiros, mísseis e canhões, então servem de cobertura (`src/sim/field.rs`). Mísseis e capitães automáticos contornam as rochas. Bater a menos de 6 m/s só arranha; acima de 260 m/s a nave se parte.

Naves também batem umas nas outras, aliadas ou não. A mais pesada sofre menos, porque a velocidade do choque é dividida pela massa. No meio disso, quebram as peças perto do ponto atingido, e a tripulação pode se ferir. Caças não batem em naves do próprio lado.

## Recuar

Uma nave em retirada escapa quando fica a 22 km de todos os inimigos. Capitães automáticos recuam quando perdem as armas ou mais da metade da tripulação, exceto quem defende uma estação.

## Mira e reparos

`H` escolhe o sistema visado: motor, reator, railgun ou paiol. Tripulações com habilidade a partir de 45% também escolhem.

Os engenheiros têm posição a bordo (`src/sim/repair.rs`). Quando algo quebra, os mais próximos andam até lá, e o conserto só começa quando chegam. Cada peça comporta até três pessoas, e naves com muita gente trabalham em várias peças ao mesmo tempo. Acima de 1,5 g eles andam mais devagar.

Sozinhos, eles apagam incêndios primeiro e seguem uma ordem de urgência até cada peça chegar a 70%, quando ela volta a render tudo. `N` abre o quadro de avarias, que mostra cada peça com nome, integridade e quem está nela ou a caminho. Clicar em uma peça a põe na frente de todas e leva o conserto até 95%.

## Campanha

As regras ficam em `src/campaign.rs`, sem nada de tela.

- Quatro setores, cada um com cinco colunas de paradas e um bloqueio no fim.
- No setor 1 só aparecem naves de posto I e II, inimigas ou à venda; cada setor seguinte traz mais dois postos.
- Cada viagem aumenta a perseguição em 1. Em 6, a próxima batalha fica mais dura; vencer zera a conta.
- Entre paradas, a tripulação recupera 12% de cada sistema não destruído, um pouco de munição, um quarto dos feridos e um oficial ferido.
- Uma nave com pouca gente recebe parte da tripulação das outras. Se a esquadra não tem de onde tirar, ela fica para trás, e quem estava a bordo se divide entre as que seguem.
- Recrutar preenche todos os postos vazios. Os recrutas não têm experiência e baixam a média da nave.
- Nave que não pode voar é rebocada se a batalha foi vencida e perdida se não foi.
- Batalhas sobrevividas melhoram a pontaria em até 25%.
- Fechar o jogo no meio de uma batalha conta como retirada às pressas.

### Abordagem

Vencida a batalha, até três naves inimigas que ficaram à deriva podem ser abordadas, uma por vez e só antes de seguir viagem (`src/boarding.rs`). A equipe leva um terço das pessoas aptas que não fazem falta para voar, até 120.

| Alvo | Chance de partida | O que rende |
| --- | --- | --- |
| Munição | 72% | metade dos paióis de toda a esquadra |
| Peças | 60% | 14, 26 ou 44 suprimentos, conforme o porte |
| A nave | 34% | ela entra na esquadra, avariada e com um terço da munição |

O que conta é a proporção entre a equipe e quem ficou a bordo: sozinha, a equipe soma 30 pontos, e em número igual, nenhum. Uma tripulação experiente soma até 15. Quem resiste a bordo fere ou mata gente da equipe, principalmente quando a abordagem falha. O resultado é sorteado com a semente da campanha, então reabrir o jogo não muda nada.

## Com mais gente

- Batalha livre: quem entra na sala começa do lado do anfitrião. Ele pode pôr cada pessoa em A, B ou C, e cada convidado muda o seu próprio lado. Quando o lado do anfitrião muda de letra, quem estava com ele vai junto.
- Operações: cada convidado entra ao lado da nave capitânia e traz mais um inimigo, a partir dos 25 s.
- Sobrevivência: o orçamento de cada onda é multiplicado pelo número de pessoas.
- Campanha: os convidados assumem as naves da esquadra, na ordem. Quem sobra recebe uma nave leve emprestada, que não fica com a campanha.
- Em Rota de fuga, quem precisa escapar é a nave de quem criou a sala.
- Partidas online não contam para os recordes de operações e de sobrevivência.

## Balanceamento

Medido em 2026-12-28, sempre com o piloto automático dos dois lados.

Mísseis que passam de uma salva de 8, com a nave parada, em média das três nações:

| Linha | I | II | III | IV | V | VI | VII | VIII |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Escolta | 4,4 | 1,0 | 0,1 | 0,9 | 0 | 0 | 0 | 0 |
| Mísseis | 5,6 | 4,7 | 3,5 | 4,0 | 0 | 0,9 | 0,2 | 0 |
| Linha | 3,8 | 3,3 | 2,3 | 1,6 | 1,8 | 1,4 | 0,5 | 2,2 |
| Artilharia | 4,7 | 4,0 | 3,2 | 4,8 | 2,4 | 2,4 | 1,0 | 0,2 |
| Assalto | 5,6 | 4,7 | 4,1 | 2,2 | 2,1 | 1,0 | 4,3 | 2,0 |
| Porta-naves | | | | | | | 0 | 0 |
| Guerra eletrônica | | | | | 0 | | | |
| Apoio | | | | 0,1 | | | | |

O assalto deixa passar mais mísseis porque sai do estaleiro com a fita de tungstênio, feita contra naves. Nos dois últimos postos, o Ferrão e o Martelete também trocam cadência por perfuração.

Duelos vencidos contra todas as outras naves do mesmo posto, a 14 km:

| Linha | Coalizão | Diretório | Frente | Todas |
| --- | --- | --- | --- | --- |
| Escolta | 52% | 58% | 52% | 54% |
| Mísseis | 36% | 53% | 42% | 44% |
| Linha | 51% | 48% | 52% | 50% |
| Artilharia | 47% | 50% | 48% | 48% |
| Assalto | 59% | 74% | 59% | 64% |
| Porta-naves | 27% | 36% | 35% | 33% |
| Guerra eletrônica | 30% | 46% | 25% | 34% |
| Apoio | 13% | 44% | 15% | 24% |
| Todas | 46% | 55% | 49% | |

Um duelo dura em média 95 s, e 0,38 nave explode em cada um. Das 132 classes, 103 vencem entre 30% e 70%. Hathor (79%), Anat e Maat (77%) são as que mais passam dessa faixa, e Hudson (13%), Suttung (15%) e Coral (17%) ficam mais abaixo. Entre as que têm arma própria, Atla (75%) e Afrodite (18%) são os extremos. Artilharia, mísseis pesados, porta-naves e as naves que acompanham a esquadra dependem de distância e de companhia, que o duelo não dá a eles. O Diretório ganhou quatro pontos desde a 0.4.0.

`docs/balance` tem o relatório completo de cada versão. Para medir de novo, depois de mudar um número:

```bash
./scripts/balance.sh 0.5.0      # grava docs/balance/0.5.0.txt
git diff --no-index docs/balance/0.4.0.txt docs/balance/0.5.0.txt
```

As sementes são fixas, então o mesmo código dá sempre o mesmo arquivo, e qualquer diferença vem do que mudou. Uma piora não impede a publicação, mas precisa ser intencional: se o motivo não for óbvio, registre-o em `docs/decisions.md`. Para rodar um só relatório, use o nome dele, como em `cargo test --release --lib leakage_report -- --ignored --nocapture`.

Nas operações, o piloto automático vence entre 0% e 100% das vezes, conforme a nave: "Quatro braços" e "Comboio de gelo" são as mais fáceis. "Uma só ogiva" (5 vitórias em 40) e "Barril de pólvora" (2 em 40) são as mais difíceis para ele. Ele não terminou nenhuma de 30 campanhas, chegando em geral aos setores 2 e 3. Uma pessoa deve ir melhor, porque ele não planeja a rota nem as compras e foge do bloqueio quando perde as armas.
