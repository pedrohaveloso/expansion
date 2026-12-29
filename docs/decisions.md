# Decisões

Registro em ordem cronológica. Uma decisão revista ganha uma entrada nova que aponta para a antiga.

## 2026-12-25: universo original

A ideia inicial era usar as facções, bandeiras e naves de uma série de TV. O jogo usa um universo próprio, porque esses desenhos têm dono. Da ficção científica realista ficam as mecânicas: inércia, virar para frear, defesa de ponto, munição contada e aceleração que machuca a tripulação.

## 2026-12-25: Bevy sobre Vulkan

O Bevy renderiza por wgpu, que usa Vulkan no Linux e no Windows. Isso evita escrever à mão iluminação PBR, sombras, bloom, interface e áudio. A placa de referência é uma GTX 1050 com 2 GB de memória de vídeo, então texturas e malhas são dimensionadas para ela.

## 2026-12-25: simulação separada da renderização

A batalha é uma struct comum que avança em passos fixos. Isso permite rodar centenas de duelos sem abrir janela para balancear armas, e testar cada regra de dano isoladamente.

## 2026-12-25: dano sem pontos de vida

Cada projétil é um raio que atravessa blindagem, módulos e pessoas em ordem. O casco não tem integridade total. Uma nave sai de combate quando perde a tripulação, quando perde motor e armas, ou quando o reator ou o paiol explode.

## 2026-12-25: posições em f64

Uma batalha pode derivar centenas de quilômetros. A simulação guarda posições em `f64`, e a renderização as converte para `f32` em relação à câmera, o que evita tremor longe da origem.

## 2026-12-25: geometria e texturas geradas por código

As naves, as texturas, as bandeiras e os sons são gerados em Rust na inicialização. Não há arquivos de arte externos para licenciar, e a mesma tabela de módulos define onde a nave é atingida e onde a peça aparece.

## 2026-12-25: som só dentro do casco

Só se ouve o que faz tremer o próprio casco: armas da nave, impactos, motor e alarmes. Explosões distantes são mudas, porque não há ar para transmitir o som.

## 2026-12-25: defesa de ponto calibrada por salva

Um ou dois torpedos quase nunca passam, e salvas de seis a oito começam a furar a defesa. Isso faz valer a pena guardar torpedos para lançar juntos e destruir canhões antes da salva.

## 2026-12-25: calor e radiadores

Radiadores expostos entram como módulo atingível para dar uma escolha durante o combate: dissipar calor ou proteger as peças.

## 2026-12-25: exceção no cargo deny

`ttf-parser` consta como sem manutenção e chega apenas pelo Bevy. A exceção está em `deny.toml` e deve sair quando o Bevy trocar a dependência.

## 2026-12-25: a câmera não gira a nave

O mouse só olha. `W` vira a nave para a câmera e acelera, `S` vira para o lado oposto e acelera, e soltar a tecla desliga o motor. Assim dá para observar a batalha sem gastar manobra, e virar para frear acontece com uma tecla. `Shift` e `Ctrl` ajustam a potência, com uma parada em 100% para a queima máxima ser escolha, e não acidente.

## 2026-12-25: jatos de manobra deduzidos da física

A simulação informa o torque aplicado, e a tela acende só os bocais que produziriam aquele movimento. Nenhuma animação é decorativa: propulsor destruído não acende.

## 2026-12-25: sons abafados pelo casco

Os sons deviam lembrar mais as batalhas espaciais de séries. A referência foram só características gerais de alguns trechos (cerca de 75% da energia abaixo de 200 Hz, quase nada acima de 2 kHz), e nenhuma gravação entrou no projeto. Os sons continuam sintetizados do zero, com um filtro que imita a vibração chegando pelo casco. Um teste em `audio.rs` protege esse perfil.

## 2026-12-25: até três lados e 16 naves

Cada nação escolhe um lado, então cabem duelos, alianças e batalhas de três nações com a mesma regra de vitória. O limite de 16 naves foi escolhido pensando na GTX 1050.

## 2026-12-25: cinco modos em vez de um

A pesquisa registrada em `design.md` mostrou que jogadores desse gênero querem continuidade entre batalhas, objetivos variados e liberdade para montar batalhas sem desbloquear nada. Cada modo atende um desses pedidos, e todos usam a mesma simulação.

## 2026-12-25: perder a nave não encerra a batalha

Os aliados continuam lutando e a câmera os acompanha. Na campanha, sair cedo salva quem ainda pode voar.

## 2026-12-25: toda esquadra consegue lutar de novo

Simulações mostraram campanhas presas, sem munição e sem suprimentos. A tripulação passou a remontar parte da munição a cada viagem.

## 2026-12-25: cada capitão tem semente própria

As sementes vinham da posição inicial, igual em todas as batalhas, e a IA abria sempre com a mesma jogada. Agora são sorteadas com a batalha, que continua reproduzível por semente.

## 2026-12-25: serde e serde_json

Entraram para salvar preferências, recordes e campanha. O Bevy já dependia dos dois, então nada novo é baixado.

## 2026-12-25: W corrige a deriva, X para, mapa leva

Substitui a regra de `W` e `S` descrita em "a câmera não gira a nave". A nave era difícil de controlar: apontar e acelerar somava velocidades, e a nave nunca ia para onde se olhava. Com a assistência, `W` cancela a deriva, `X` para a nave e `E` ou o mapa a levam a um ponto. A física não mudou, só quem faz a conta. Dá para desligar em Configurações.

## 2026-12-25: olhar livre com o motor ligado

Com o motor ligado, a câmera ficava presa ao rumo. `W` duas vezes mantém o rumo e libera a câmera; `C` faz o mesmo enquanto for segurado. Para isso, descer pelos propulsores passou de `C` para `Z`, igualar velocidade passou para `Y` e a rolagem manual saiu, porque o horizonte se nivela sozinho.

## 2026-12-25: mapa com grade e hastes

O campo é tridimensional, e um mapa de cima esconderia a altura. O mapa mostra a cena de fora, com uma grade no nível da nave e uma haste ligando cada objeto a ela. O clique escolhe o ponto na grade e o arraste vertical dá a altura.

## 2026-12-25: um tiro pode destruir, conforme o lugar

O critério é o do modo realista de War Thunder: se o tiro acerta um ponto que destruiria a nave, ela é destruída. Um limite de dano por tiro foi considerado e descartado. O que impede mortes logo no início é a trava de armas de 12 s.

## 2026-12-25: giro limitado por aceleração na ponta

O giro era lento, e um mais rápido ainda é realista. O limite passou a ser o que a tripulação e a estrutura aguentam na extremidade do casco: 5 g sustentados e 3 g de arranque. As corvetas ficaram cerca de 45% mais rápidas, e os cruzadores, mais que o dobro.

## 2026-12-25: destroços cortados em pedaços irregulares

Antes a nave se separava em proa, meio e popa. Agora o corte segue células irregulares com ruído, e um interior é gerado para aparecer nos rasgos. O corte é feito por classe e só para as naves da batalha, porque guardar os pedaços de todas ocuparia memória demais.

## 2026-12-25: oito classes por nação

Quatro classes por nação davam pouca variedade. Entraram 12, com desenhos próprios e um papel que as antigas não cobriam: batedor, escolta antitorpedo, atirador, aríete, barcaça de torpedos. Missões com papéis fixos continuam usando a linha principal de quatro classes, para não refazer o equilíbrio delas.

## 2026-12-25: só as naves em uso ocupam a placa de vídeo

Com 26 modelos carregados, o passeio automático esgotou os 2 GB da GTX 1050 e o jogo fechou. Os modelos passaram a ficar na memória principal, e a placa recebe apenas os da batalha ou o do menu. O wgpu também roda no modo econômico de memória. O pico medido no passeio caiu de cerca de 1,3 GB para 860 MB, sem contar os outros programas abertos.

## 2026-12-25: assistência de voo desligada por padrão

A correção automática tirava o controle da deriva de quem pilota. `W` volta a somar velocidade na direção da câmera, sem corrigir a deriva. Parar, viajar até um ponto e igualar velocidade continuam automáticos, porque são ordens diretas.

## 2026-12-25: partidas online com um computador decidindo

A partida online não pode exigir outra instalação e precisa de pouco atraso. Um dos computadores decide a batalha e os outros acompanham com previsão e correção. Fazer cada um calcular tudo sozinho foi descartado, porque Linux e Windows podem arredondar senos e cossenos de forma diferente, e as batalhas se separariam aos poucos.

## 2026-12-25: iroh para a conexão

Oferece código de convite, conexão direta através de roteadores e um caminho por servidor quando ela falha, com criptografia, tudo dentro do executável. As alternativas pediam abrir portas ou instalar uma rede virtual. Em troca, entram muitas dependências, e o primeiro contato passa pelos servidores públicos do projeto, que não têm garantia de funcionamento. `tokio` veio junto porque a iroh precisa dele, e `postcard` porque gera mensagens menores que JSON.

## 2026-12-25: o código da sala não mostra o endereço de casa

O código leva a identidade da sala e o servidor de encontro, sem o IP. Só há IP no código quando não existe servidor disponível, e nesse caso ele só funciona na mesma rede.

## 2026-12-25: até quatro pessoas

É o que cabe com folga no envio de uma conexão doméstica e no limite de 16 naves.

## 2026-12-25: nomes novos para nações, classes e naves

Os nomes eram pouco militares e não tinham ligação com as nações. As nações passaram a se chamar Coalizão Terrestre, Diretório de Vênus e Frente Livre de Saturno. Cada uma tem um tema para as classes (estreitos e oceanos, relevo de Vênus, luas de Saturno) e um prefixo para as naves. As entradas anteriores deste arquivo usam os nomes antigos.

## 2026-12-25: o jogo se chama Expansion

O nome anterior, Cold Vector, aparece só em mensagens antigas de commit. Mudaram também o executável, a pasta de dados e o ícone.

## 2026-12-25: atualização automática e obrigatória

Distribuir um arquivo novo a cada mudança não é prático. O jogo consulta a última versão ao abrir, baixa, confere e troca o próprio executável. É obrigatória quando há internet, porque uma partida online exige que todos tenham a mesma versão. Se a consulta falhar, o jogo abre como está; se o download falhar, a pessoa escolhe entre tentar de novo e jogar.

Um programa separado para atualizar foi descartado: seria mais um arquivo para enviar, e o jogo consegue fazer isso sozinho, porque o Windows deixa renomear um executável aberto.

## 2026-12-25: versões assinadas

Quem conseguisse trocar os arquivos publicados poderia rodar qualquer coisa no computador dos jogadores. Por isso cada versão leva uma assinatura Ed25519, feita com uma chave que fica fora do repositório, e o jogo recusa o que não confere. A assinatura cobre o número da versão e o hash de cada arquivo.

`reqwest`, `rustls`, `blake3` e `ruzstd` viraram dependências diretas, mas já vinham com a iroh e o Bevy.

## 2026-12-25: dois repositórios públicos

O código fica em `expansion` e o jogo compilado em `expansion-releases`, para que a página de download mostre só o jogo e o código possa mudar de lugar ou de visibilidade sem afetar as atualizações. O das versões precisa ser público, porque um privado exigiria uma senha dentro do executável. O endereço dele está gravado nos jogos instalados: para trocá-lo, é preciso publicar antes, no endereço antigo, uma versão que aponte para o novo.

## 2026-12-25: árvores de tecnologia com 40 naves por nação

A referência de estrutura é War Thunder: a árvore desce por postos, em colunas por tipo de nave, e o jogador começa com uma nave básica. São cinco linhas porque cinco papéis se distinguem de verdade nesta simulação: velocidade e defesa, mísseis, equilíbrio, railgun e blindagem. Algumas naves abrem dois ou três caminhos, para a escolha importar.

Substitui as oito classes por nação. A batalha personalizada aceita qualquer nave, para não travar quem só quer experimentar. Os outros modos exigem pesquisa, porque sem isso a árvore não teria função.

## 2026-12-25: um modelo para cada nave

Nenhum casco é genérico. Cada classe parte de uma ideia (um canhão com cabine, um tambor revólver, uma harpa de mísseis, uma refinaria armada) e tem função própria em `view/hulls/`. As ferramentas comuns ficam em `kit.rs` e carregam só os hábitos de cada nação, não formas prontas.

## 2026-12-25: armas não atravessam a própria nave

Alguns tiros passavam por dentro da própria nave, inclusive em classes antigas: as torres do Adriático e do Atlântico atiravam através do escudo de proa, e os mísseis da Dafne, do Jápeto e do Mimas saíam pela cabine. As torres subiram para barbetas, os tubos mudaram de lugar e, em batalha, uma arma com o casco na frente segura o tiro. A nave também rola sozinha para dar linha de tiro às torres.

## 2026-12-25: cada nação com suas armas, e alcance de míssil

Antes todas as naves tinham o mesmo míssil, a mesma railgun e o mesmo canhão. Agora são 18 mísseis, 12 railguns e 9 canhões. O alcance vem do motor e da bateria do míssil e depende do movimento do alvo, então a interface calcula dois limites, com o alvo parado e com o alvo fugindo, em vez de mostrar um número fixo.

## 2026-12-25: pilotagem estabilizada por padrão

Em partidas reais, o voo se mostrou difícil. Este é um meio-termo que continua realista: motor, giro e propulsores ficaram mais fortes, e os propulsores passaram a gastar a deriva lateral sozinhos. A velocidade para a frente continua intacta e virar ainda exige planejar. Substitui a decisão "assistência de voo desligada por padrão"; a inércia pura continua em Configurações. Um limite de velocidade foi descartado, porque tiraria a manobra de virar e frear.

## 2026-12-25: texturas com o dobro da resolução e menos memória

O objetivo era mais detalhe sem o jogo pesar mais. Comprimidas em BC1 e BC5, as texturas de 2048 ocupam menos que as de 1024 sem compressão. A compressão é feita na abertura, e não guardada em arquivo: as texturas continuam geradas por código e o executável não cresce.

## 2026-12-25: imagens da árvore na mesma escala

Na árvore, naves de 28 m e de 218 m pareciam iguais. Todas usam agora os mesmos metros por pixel. Como as menores ficam pequenas, clicar abre a nave em 3D ao lado, para girar e aproximar. As imagens são desenhadas pelo processador a partir dos modelos, para nunca ficarem desatualizadas nem ocuparem espaço no executável.

## 2026-12-25: dez lugares

Um cenário novo só com outro planeta ao fundo não mudaria a batalha. Por isso alguns mudam os obstáculos: anéis em disco, tanques em órbita, destroços, um cometa.

## 2026-12-25: equilíbrio medido em 3.360 duelos

Com 120 classes, conferir uma por uma na mão não funciona. O relatório de duelos põe cada classe contra todas as outras do mesmo posto, e um script ajustou cadência e blindagem das que ficavam fora da faixa. O ajuste mostrou que o assalto vencia demais por causa dos canhões contra naves, e não da chapa, então foram eles que perderam força.

Um duelo não mede tudo. Naves de artilharia e de mísseis pesados rendem mais com escolta, por isso algumas ficaram abaixo da média de propósito.

## 2026-12-26: limites contra um jogo modificado do outro lado

Uma auditoria mostrou que alguém com o código da sala podia ocupar a memória do anfitrião ou todos os lugares, e que um anfitrião modificado podia fechar o jogo do convidado, encher a batalha de naves ou dar pesquisa sem fim. Agora as filas e o número de naves têm limite, e dados que citam naves inexistentes são ignorados. As mensagens continuam iguais, então `PROTOCOL` não mudou.

Quem conta os acertos numa partida pela rede é o anfitrião, por isso cada uma rende no máximo 10.000 pontos de pesquisa. Recalcular os acertos no computador do convidado não serviria, porque a cópia da batalha não decide dano.

## 2026-12-26: um salvamento ilegível é guardado

Um arquivo que o jogo não entendia era tratado como ausente, e o salvamento seguinte gravava por cima. Mudar o identificador de uma classe de nave bastaria para zerar a carreira de quem atualizasse. Agora o arquivo é renomeado para `career.old-1.json`, com o próximo número livre, antes de o jogo começar do zero.

Isso evita a perda definitiva, mas quem joga ainda veria a carreira vazia. Por isso `tests/saves` tem os arquivos que cada versão publicada gravava, e os testes exigem que todos continuem abrindo sem perder nenhum valor. A campanha é a exceção: ela pode recusar formatos antigos, desde que `VERSION` mude.

## 2026-12-26: a publicação confere o que era só combinado

Aumentar `PROTOCOL`, medir o equilíbrio e escrever o que mudou dependiam de alguém lembrar. `scripts/check-release.sh` compara o código com a última versão e recusa a publicação quando falta algo. Nem toda mudança na simulação separa as versões, então quem publica pode declarar que elas ainda jogam juntas.

Os relatórios de equilíbrio passaram a ficar em `docs/balance`, um arquivo por versão. As sementes são fixas, então a diferença entre dois arquivos vem do código.

## 2026-12-26: testes no Windows

A versão de Windows é compilada no Linux, e nada rodava lá antes de chegar aos jogadores. A troca do executável em uso, a pasta de dados e a rede dependem do sistema, por isso os testes rodam também em um Windows do GitHub Actions. O restante continua local, no prek e na publicação.

## 2026-12-26: licença GPL 3.0 ou posterior

Sem licença, ninguém tinha permissão clara para usar ou modificar o código. A GPL dá essa permissão e mantém abertas as versões que outras pessoas distribuírem. É a versão 3 porque várias dependências usam a Apache 2.0, que não combina com a GPL 2.

## 2026-12-26: interface pintada como o casco

As telas eram caixas pretas com contorno fino, texto pequeno e o mesmo peso para tudo, com metade da janela vazia e a nave cortada. Os menus passaram a ter a pintura da nação da nave em uso, com um só próximo passo em destaque. Na batalha a pintura some, porque lá a cor precisa significar alguma coisa. As regras estão em `DESIGN.md`.

A fonte passou de Inter para Barlow, também OFL: condensada, com mais texto em tamanho maior no mesmo espaço, e com cara de letreiro pintado.

## 2026-12-26: cada arma com seu modelo

Eram 39 armas com nomes e números diferentes e três desenhos, um por nação. A diferença só existia no texto. Agora cada uma tem um modelo, usado na batalha e nas imagens da interface, para que a pessoa reconheça na tela o que está voando.

## 2026-12-26: skill de interface no repositório

A skill [impeccable](https://github.com/pbakaus/impeccable) (Apache 2.0) fica em `.claude/skills/impeccable`, com `PRODUCT.md` e `DESIGN.md` na raiz, para que qualquer pessoa ou agente siga o mesmo sistema visual. O detector automático dela não foi ligado: ele só lê HTML e CSS.

## 2026-12-26: tabuleiro por eras no lugar da grade

A árvore era uma grade de cinco colunas por oito linhas, igual nas três nações. Agora cada nação tem um tabuleiro próprio, dividido em eras, com ano, história e descendência para cada nave. A posição deixou de vir do posto e da linha e passou a ser escrita à mão em `lineage.rs`. Isso dá mais trabalho a cada nave nova, mas mostra de onde ela veio.

O preço e o equilíbrio continuam dependendo do posto. Quem já tinha naves não perde nenhuma.

## 2026-12-26: cartões das naves embutidos

Substitui "imagens da árvore na mesma escala". Desenhar 120 imagens ao abrir a árvore levava segundos. As 131 imagens agora vão prontas no executável e somam 3 MB, de um total de mais de 100. Um teste desenha todas de novo e compara, para nenhuma ficar desatualizada.

A escala comum também saiu. No cartão menor do tabuleiro, uma corveta teria 11 pixels. As naves grandes continuam maiores, em proporção mais suave.

## 2026-12-26: fotografias dos planetas

Substitui a parte de "texturas geradas por código" que falava dos planetas. Os continentes sorteados não lembravam a Terra. Os mapas são do Solar System Scope, sob CC BY 4.0, e somam 10 MB. Cascos, máquinas, rochas e bandeiras continuam pintados por código, porque pertencem ao universo do jogo.

## 2026-12-26: sons feitos de gravações

Os efeitos eram só tons e ruído. Agora partem de gravações de domínio público de batidas em metal, disparos e explosões, com a velocidade reduzida e misturadas ao tranco que cada arma daria no casco. Só entram gravações CC0 ou de domínio público, para o jogo continuar livre. A música e os avisos seguem sintetizados.

## 2026-12-26: porta-naves no fim da árvore

O porta-naves chega nos postos VII e VIII porque depende de uma frota em volta. As naves de ataque são naves completas, com a mesma física e as mesmas regras de dano, o que limita a quantidade a 12 por porta-naves.

As ordens normais vão para duas esquadrilhas. Comandar cada caça tiraria a atenção da própria nave, e uma ordem só para todos impediria atacar e se proteger ao mesmo tempo.

Em um duelo sozinho ele perde mais do que ganha, e isso é intencional.

## 2026-12-26: armas especiais no lugar de canhões

Lasers, obuseiros, foguetes e minas ocupam o lugar de canhões de defesa que já existiam. Quem ganha uma arma nova perde defesa, e os cascos não precisaram crescer. Cada tipo se baseia em algo que funciona hoje ou está em teste. Ficaram de fora armas que dependem de física inventada.

## 2026-12-26: munição escolhida nave por nave

Uma lista igual para todas faria cada nave aceitar qualquer coisa. Cada classe tem a sua, escrita à mão, com o que combina com o papel dela. O volume do paiol é fixo, então a escolha é sempre uma troca.

## 2026-12-26: engenheiros andam até a avaria

O conserto começava na hora, e `N` escolhia só entre quatro categorias. Agora a distância até a peça e a aceleração da nave contam, e o quadro de avarias mostra o que está acontecendo. Sem nenhuma ordem, a tripulação escolhe sozinha o que consertar.

## 2026-12-26: lista de teclas só quando pedida

Uma lista curta de teclas abria sozinha na batalha e ocupava um canto da tela. Os treinos já ensinam essas teclas, então ficou apenas a lista completa, em `F1`, com um lembrete pequeno no alto. A opção "Teclas na batalha" saiu das configurações.

## 2026-12-26: um tipo de caça por esquadrilha

A escolha vale para a esquadrilha inteira, porque as ordens normais também valem. Misturar uma bombardeira com interceptadoras faria metade do grupo chegar atrasada.

## 2026-12-26: caças entram e saem pela porta

Eles apareciam já do lado de fora e sumiam perto de qualquer ponto do casco. Agora partem de dentro do hangar e só pousam em frente a uma porta aberta. Um braço os puxa nos últimos metros, porque a porta de uma nave que gira se move rápido demais para o piloto automático acompanhar.

## 2026-12-26: esquadrilhas têm painel próprio

O estado de duas esquadrilhas não cabia em um espaço da barra de armas, e o texto cobria a imagem. A barra ficou só com a seleção, e o resto foi para um painel no canto inferior esquerdo, abaixo do radar.

## 2026-12-26: canhões começam em fogo livre

O modo de defesa ignorava naves ao lado, e quem não conhecia a tecla `R` perdia essa parte do armamento. Em fogo livre os canhões continuam dando prioridade aos mísseis.

## 2026-12-26: poucos avisos de míssil

Com muitos mísseis chegando, os bipes se juntavam e cobriam os outros sons. Agora há um aviso quando a salva aparece e outros espaçados até ela acabar. A quantidade e o tempo ficam na tela.

## 2026-12-26: armas especiais revistas uma a uma

Fenrir, Farbauti, Erríapo, Fornjot e Hipérion tinham armas que não alcançavam a distância em que elas lutam. As quatro primeiras receberam o laser de defesa, e a Hipérion, minas. Em nove naves a arma mudou de lugar, porque o casco tapava o tiro para a frente.

## 2026-12-26: inimigo à esquerda, nossa nave à direita

Os painéis da batalha formam duas colunas da mesma largura. Em cima fica o estado de cada nave e, embaixo, o que serve para agir: radar e esquadrilhas de um lado, o último impacto do outro. O registro de acontecimentos fica sob a nossa nave, porque quase sempre fala dela. O painel do alvo encolheu, já que a imagem conta mais do que os números.

## 2026-12-26: ordens e câmera para um caça só

Uma ordem individual serve para recolher um caça avariado ou deixar um só de guarda sem parar a esquadrilha. A câmera do caça é apenas uma vista: pilotar dois lugares ao mesmo tempo deixaria a nave principal sem comando.

## 2026-12-26: teclas revistas

`Ctrl` passou a descer, porque faz par com `Espaço`, e a potência ficou em `Shift` e `Z`. A pausa tática ganhou `Q`, que se alcança sem tirar a mão do movimento. As teclas `6` e `O` são dos caças. As outras continuaram onde estavam.

## 2026-12-26: peças destruídas ficam visíveis

Um canhão destruído sumia de um quadro para o outro. Agora deixa um toco queimado e um pedaço à deriva. Cada destroço só é criado quando a peça se perde, e há no máximo 60 pedaços soltos ao mesmo tempo, para não pesar em batalhas grandes.

## 2026-12-26: até 64 naves, ou 16 com amigos

Substitui o limite de 16 naves de "até três lados e 16 naves". Ele vinha do que a GTX 1050 desenhava na época, e o gargalo real era outro: cada projétil era comparado com todas as naves e todos os mísseis. Com isso resolvido, 64 naves cabem na placa de referência.

Pela rede o limite continua em 16, porque o estado de cada nave é enviado várias vezes por segundo e precisa caber na conexão de quem hospeda.

Os capitães automáticos passaram a decidir todos sobre o mesmo instante. Antes cada um já via as ordens dos anteriores, o que impedia dividir o trabalho entre núcleos.

## 2026-12-26: nenhuma peça solta

Um teste novo monta cada nave e procura partes que não tocam em nada. Encontrou 152, em 46 naves. Quatro cascos partidos em dois foram corrigidos à mão, e as peças pequenas ganharam suportes calculados. Procurar durante o jogo atrasaria o carregamento, por isso os suportes ficam prontos em um arquivo.

## 2026-12-26: carregar atrás de uma tela

O Bevy não desenha nada até terminar os sistemas de abertura, e a pintura das texturas deixava a janela preta por cerca de seis segundos. Agora ela roda fora da linha principal, e `splash.rs` toma o lugar do `Main` até o resultado chegar. A pintura espera o primeiro quadro sair, porque ocupa todos os núcleos e, começando junto, segurava esse quadro por quase quatro segundos.

A tela seguinte só some quando os modelos estão prontos, a placa de vídeo terminou de preparar os materiais e seis quadros seguidos saíram rápidos. Em um computador que nunca chega a esse ritmo, ela sai após seis segundos com os modelos prontos. O relógio da batalha fica parado até lá.

## 2026-12-26: assistir depois de perder a nave

Completa "som só dentro do casco": quem perdeu a nave ouve o casco da nave que acompanha. A câmera livre não está dentro de nenhum, então só capta o que acontece perto dela. As duas vistas são locais e não mandam nada pela rede, por isso funcionam do mesmo jeito com amigos.

## 2026-12-26: `Esc` fecha antes de abrir

`Esc` abria o menu por cima do mapa e do quadro de avarias. Ele passou a fechar primeiro o que estiver aberto, um de cada vez, e só então chega ao menu.

## 2026-12-26: medir antes de otimizar

A queda para 31 quadros com 64 naves parecia ser da placa de vídeo. A medição mostrou o contrário: a placa trabalhava cerca de 5 ms por quadro, e a linha principal, 28. O que mais pesava era refazer as malhas de partículas, que passaram a ser montadas na placa. A resolução automática entrou assim mesmo, para placas mais fracas e para quando outro programa disputa a placa.

Compilar o nosso código com otimização total quase não mudou o tempo, então a versão de desenvolvimento serve para medir.

## 2026-12-26: `mimalloc` no lugar do alocador do sistema

No Linux, o alocador padrão guarda para cada thread a memória que ela usou, e o jogo faz modelos e texturas em muitas. Uma batalha de 64 naves ocupava 2,2 GB, dos quais pouco mais de 1 GB em uso. O `mimalloc` devolve o resto ao sistema. A opção `no_thp` evita as páginas de 2 MB, que levavam a conta de volta a 1,5 GB.

## 2026-12-26: threads do Bevy na simulação

A simulação criava threads novas três vezes por passo, o que levava mais tempo do que algumas das contas divididas entre elas. Ela passou a usar o `ComputeTaskPool`, que já existe no jogo. É a única peça do Bevy em `sim/` além da matemática, e não muda o resultado: batalhas inteiras, comparadas antes e depois, terminaram iguais em cada posição, peça e tripulante.

## 2026-12-26: 64 naves também com amigos

Revê "até 64 naves, ou 16 com amigos". O limite vinha do tamanho dos envios, e a medição mostrou que quase tudo era desperdício: cada míssil ocupava 150 bytes em todos os boletins, embora a cópia já soubesse conduzi-lo. Com 64 naves, cada convidado recebia 1 MB/s em média. Com o formato novo são cerca de 100 KB/s, menos do que uma batalha de 16 naves gastava antes.

As naves distantes passaram a ser corrigidas quase sete vezes por segundo, em vez de vinte. Em um teste com 64 naves, atraso e perda de pacotes, metade delas fica a menos de um metro do lugar certo, e 99%, a menos de doze.

## 2026-12-26: total de naves dividido por igual

Os atalhos de 16 contra 16 e 32 contra 32 saíram. "Esquadras" e "Três nações" agora aceitam qualquer total, e os lados ficam sempre do mesmo tamanho. As naves de quem joga contam no lado delas, para que chegar mais um amigo não desequilibre a batalha ao dividir de novo.

## 2026-12-26: fogo só onde há o que queimar

As explosões eram riscos saindo de um ponto e discos de luz. Três estilos foram filmados na mesma batalha: um fiel ao vácuo, com clarão, casca de gás e metal derretido; um com animação de fogo filmada; e um de gás quente desenhado por código. Ficou o terceiro, com o fogo encurtado para meio segundo e a casca do primeiro. Uma nave leva propelente, munição e ar, então uma chama breve faz sentido nela, e mostra de longe que algo foi atingido. No espaço aberto nada queima.

A animação pronta foi descartada porque todas as explosões sairiam iguais. O desenho por código também ficou mais leve do que o antigo: com a explosão cobrindo a tela, o jogo passou de 49 para 60 quadros por segundo.

## 2026-12-27: texto de 18 px

Os painéis da batalha usavam letras de 14 e 15 px, e a opção de aumentar a interface quase não tinha efeito em 1080 linhas, porque a tela já estava cheia. O mínimo passou a ser 18 px, o recomendado para computador nas diretrizes de acessibilidade do Xbox. Os painéis laterais ficaram 32 px mais largos, e a barra de armas ganhou o espaço apertando as folgas.

## 2026-12-27: análise de proteção com as regras da batalha

A ficha mostra um só número de blindagem, o da chapa mais grossa, e não dizia por que um tiro entra de lado e para na proa. A análise escolhe a arma direto, sem passar por uma nave que a leve, e usa as mesmas funções da batalha, para nunca discordar dela.

## 2026-12-27: o relatório mostra o tiro que decidiu

O projeto prometia explicar toda derrota, e o relatório tinha uma frase. Os dados de cada impacto já existiam e eram descartados. Agora os 48 acertos mais graves ficam guardados com o estado da nave naquele instante. O que decidiu é o último antes de a nave sair de combate. A frase de conselho só aparece quando mais da metade dos ferimentos tem algo em comum.

## 2026-12-27: peças que vêm com a nave

A nave só podia trocar de munição. Agora troca seis peças, e nenhuma custa pesquisa: cobrar por elas faria de uma nave recém-pesquisada uma versão pior da mesma nave, e o jogo quer decisões, não esperas. O equilíbrio vem da contrapartida de cada peça. A lista é curta e fechada, porque fusíveis, válvulas e afins dariam trabalho sem mudar a batalha.

Cada peça muda o modelo da nave. As placas são colocadas por código, seguindo a superfície de cada casco, para não exigir 126 modelos novos por tipo de blindagem.

## 2026-12-27: blindagem com furos em vez de desgaste geral

Uma barra de blindagem seria um ponto de vida com outro nome. O casco guarda o lugar de cada furo, então o que importa continua sendo onde se acerta, e dá para virar o lado inteiro para o inimigo.

## 2026-12-27: contatos em vez de naves invisíveis

Esconder a posição de uma nave no espaço não faz sentido, porque o calor aparece de qualquer distância, e deixaria a tela vazia. Os sensores escondem o que ela é e pioram a pontaria. Quem está aprendendo não é afetado: nas lições e contra recrutas tudo aparece.

O rastreio é calculado nos dois lados da rede com as mesmas regras, em vez de ser enviado. A cópia só o usa para mostrar, e quem decide os tiros continua sendo o anfitrião.

## 2026-12-27: interceptadores automáticos

Escolher qual míssil derrubar com qual interceptador viraria a tarefa principal da batalha. Eles saem sozinhos, e a decisão de quem joga é quanto espaço do paiol dar a eles.

## 2026-12-27: naves que acompanham a esquadra

Já havia seis linhas de combate, e mais um cruzador não mudaria nenhuma batalha. As naves novas têm papéis que faltavam: esconder a esquadra e mantê-la lutando. Elas ficam fora das cinco linhas, uma por nação, e não têm posto acima nem abaixo.

Tarqeq entrou no caminho entre Helena e Farbauti no tabuleiro da Frente. Quem já tinha Helena precisa agora de Tarqeq ou de Jápeto para chegar ao porta-naves. Naves já pesquisadas continuam abertas.

## 2026-12-27: a ogiva nuclear fica em uma operação

Uma arma que decide a batalha com um tiro acabaria com as outras se estivesse na carreira. Ela existe em uma operação escrita para ela, uma por batalha, e sai na nave de quem joga.

## 2026-12-27: `ab_glyph` para escrever no casco

O nome da nave é pintado em uma textura pequena e assentado sobre as chapas, como as queimaduras. O texto do Bevy só sabe desenhar na interface. `ab_glyph` já era compilado por causa das janelas do Linux e lê a mesma fonte dos menus.

## 2026-12-27: sem sombras de contato

O Bevy 0.20 traz sombras de contato calculadas na tela. Testadas na qualidade alta, elas cobriram rochas e cascos com um pontilhado, porque o cálculo conta com um filtro temporal para juntar os quadros, e o jogo usa MSAA para manter nítidos os traçantes e os textos do casco. Ficaram de fora.

## 2026-12-27: canhão de bobinas entre o obuseiro e a railgun

Faltava uma arma de longo alcance que punisse quem voa sempre na mesma direção sem depender de mísseis, que os canhões de defesa derrubam. O projétil é lento o bastante para dar tempo de reagir e corrige o rumo com uma reserva limitada, para que a resposta seja manobrar em vez de só acelerar. Nenhuma nave sai do estaleiro com ele: é uma troca feita na Oficina, no lugar da arma especial.

## 2026-12-27: a linha da railgun acompanha a nave

A linha começava em um ponto solto no espaço, com a velocidade que a nave tinha ao atirar, e só apagava depois que o projétil sumia. Com o motor ligado, ela ficava centenas de metros para trás. Agora começa no canhão e corre atrás do projétil enquanto apaga. A trajetória dos tiros não mudou: um projétil não ganha a aceleração que a nave teve depois de disparar.

## 2026-12-27: menos força para quatro naves de assalto

Maat, Anat, Ozza e Panamá venciam mais de 70% dos duelos do posto, e algumas passavam de 80%. Afinar a chapa quase não mudou nada, porque elas também ficaram mais leves. Em Maat, Anat e Ozza o que pesava era a cadência da railgun. Na Panamá era o canhão de 76 mm com fita de tungstênio, que passou a ser uma escolha da Oficina.

## 2026-12-27: metal no lugar da tinta lisa

Os menus eram placas de azul, vinho e verde vivos, com duas faixas na borda, e a batalha eram oito quadros escuros soltos nos cantos. As duas coisas não pareciam do mesmo jogo, e as cores cheias davam um ar infantil. Agora tudo é chapa de metal quase sem cor, uma liga por nação, e a cor ficou para o que informa. A fonte passou de Barlow para National Park, também OFL (trocada no dia seguinte, abaixo).

As faixas da nação continuam, só nas encostas do painel de batalha.

## 2026-12-27: um painel só na batalha, com nomes no `Alt`

Radar, alvo, nossa nave, armas e último impacto ficavam em cantos diferentes, e era preciso varrer a tela para ler a luta. Eles viraram uma chapa única no pé, com nós à esquerda e o alvo à direita, sempre no mesmo lugar. O vão no meio existe para a regra de nunca cobrir a nave de quem joga.

Quem já aprendeu não precisa ler "Calor" a batalha inteira. Os nomes e as teclas aparecem ao segurar `Alt` e ficam à mostra nas lições. Saíram da tela o esforço da tripulação e a pressão da cabine, que agora só aparecem como aviso ou chave quando importam.

## 2026-12-27: a planta é um esquema

A planta era a sombra das caixas do modelo, e em muitas naves uma peça cobria a outra. Agora ela divide cada trecho do casco entre as peças que estão nele e põe o que é externo do lado de fora, sem sobreposição em nenhuma das classes. As posições ao longo da nave continuam verdadeiras, e a altura mostra só quem está de que lado.

A câmera de impacto em raio-X saiu. O caminho do tiro aparece na planta do alvo, que já está na tela, e o relatório explica a batalha com a mesma imagem. O raio-X continua na análise de proteção.

## 2026-12-27: oficina com uma decisão de cada vez

Vinte e quatro cartões na mesma página, com frases no lugar de números, deixavam difícil saber o que comparar. A oficina mostra o que está instalado e abre a tabela de um lugar por vez, com os números lado a lado. As frases ficaram só onde não há número que diga o que a peça faz.

## 2026-12-27: o anfitrião escolhe os lados

Cada convidado escolhia o próprio lado, começando em A, e quem criava a sala com uma nave do Diretório ou da Frente ficava em B ou C, contra todos, sem perceber. Agora quem entra fica do lado do anfitrião, que pode mudar o de qualquer pessoa. O convidado ainda troca o seu. A mensagem da rede é a mesma: o anfitrião só considera pedido uma letra diferente da última que a pessoa mandou.

## 2026-12-28: IBM Plex Sans Condensed

As pontas arredondadas da National Park tiravam o peso do metal. Outras fontes livres foram comparadas na própria tela de batalha, e a IBM Plex Sans Condensed ficou: tem cantos retos, algarismos de largura fixa e cabe mais texto por linha sem descer de 18 px.

## 2026-12-28: os menus têm a cor do jogo

Trocar de nave trocava o metal de todas as telas, e o jogo não tinha aparência própria. Agora os menus são de grafite com o laranja do ícone, e o metal da nação aparece só no painel de batalha, que é parte da nave.

## 2026-12-28: placar no `Tab`

`Tab` trocava de alvo, e o placar só existia no relatório. Segurar `Tab` para ver o placar é o costume de quase todo jogo de batalha em grupo. Trocar de alvo passou para `T`, que já escolhia o alvo: um toque pega quem está na mira, e os seguintes passam por quem está perto dela.

## 2026-12-28: a esquadra se comanda no mapa

As ordens valiam para todas as naves ou para uma, escolhida às cegas com `F4`, e não dava para mandar ninguém a um lugar. A mesa ao lado do mapa mostra o que cada nave faz e aceita qualquer grupo. O canto da tela de batalha ficou só com um quadrado por nave. A ordem de ir até um ponto (`Order::Hold`) não prende a nave ali: ela vai, e luta de lá.

## 2026-12-28: armas que só uma nave tem

Com um arsenal por nação, duas naves do mesmo posto atiravam com a mesma arma e só mudava o casco. Vinte e quatro naves dos postos altos, oito por nação, ganharam uma arma própria, com modelo e números que nenhuma outra tem. As outras continuam com o arsenal comum, porque 132 armas diferentes seriam variações pequenas demais para notar. A arma sai de fábrica com a nave, e a comum continua na Oficina para quem preferir.

Os seis canhões de poucas naves também passaram a sair montados nelas. Antes só apareciam para quem abrisse a Oficina.

## 2026-12-28: a culpa é do tiro que explodiu a nave

O relatório marcava como fatal o último acerto antes de a nave sair de combate. Com dois tiros no mesmo instante, o segundo atingia destroços e levava a culpa: "entrou pela popa sem quebrar nada". Agora o próprio acerto diz o que detonou (`Impact::fatal`), e o que atinge destroços não conta para o relatório nem para o crédito do abate. Quando a nave cai depois, por um reator em falha ou por fogo no paiol, vale o último acerto naquela peça.

## 2026-12-28: `Shift` não prende no cruzeiro

Passar de 100% de potência exigia soltar a tecla e apertar de novo, e quem segurava via a barra parar no meio. A pausa no limite de cruzeiro continua, para dar tempo de soltar, mas dura um terço de segundo.

## 2026-12-28: escolher o inimigo dos modos prontos

"Duelo" e "Esquadras" punham sempre a nação seguinte do outro lado, e trocar exigia montar a frota à mão. Duas bandeiras ao lado dos modos escolhem o inimigo, e a escolha fica guardada.

## 2026-12-28: os caças obedecem como a esquadra

Os caças tinham um painel só deles, outra tecla de escolha e nenhuma ordem além de atacar e proteger. Agora aparecem no mesmo canto e na mesma mesa da esquadra. As ordens mais usadas abrem em volta da mira ao segurar `5`, para não tirar os olhos da batalha nem decorar quatro teclas. A ordem vale para todos por padrão, e quem quiser separa por esquadrilha ou por caça.

Cada porta do hangar passou a lançar um caça por vez, em vez de uma porta por vez. Com doze a bordo, o último saía dez segundos depois do primeiro.

## 2026-12-28: só a arma na mão mostra tudo

Com cinco armas, cada espaço do painel tinha 72 px para tecla, imagem, munições, canos, modo e quantidade. Alargar o painel tiraria lugar da nave. A arma em uso ficou com o dobro da largura das outras, que mostram só o que serve para decidir trocar.

## 2026-12-28: um arco diz de onde veio o tiro

A linha na planta mostra o lado da nave que foi atingido, e com a câmera solta isso não diz para onde virar a vista. Um arco em volta da mira aponta para quem atirou, no lugar em que os olhos já estão. Para canhões e railguns ele segue o atirador. Para mísseis, que chegam por outro caminho, guarda o lado da chegada. O raio é menor que a distância até a nossa nave, para não passar por cima dela. O arco nítido se confundia com as outras marcas da mira, então virou uma faixa difusa com um disco, que leva o pictograma do que o tiro quebrou.

## 2026-12-28: modelos guardados em disco

Cada nave era modelada de novo a cada abertura, e o cálculo das sombras ocupa vários núcleos. As texturas já ficavam em disco, e os modelos passaram a ficar também. Eles valem só para a mesma compilação, porque dependem de arquivos demais para listar quais, e um modelo velho em cima de regras novas mostraria uma nave que não existe mais. O limite é de 1 GB, e saem primeiro os que ninguém usa há mais tempo.

## 2026-12-28: o jogo não vai para o navegador

Uma versão para navegador foi avaliada e descartada. Lá o Bevy usa uma linha de execução só, as partidas passariam sempre por um servidor intermediário e o WebGPU ainda falta em parte dos navegadores.

## 2026-12-28: nada visível fica no plano da chapa

As bocas dos lançadores tinham a tampa no ponto exato de montagem, que costuma coincidir com a chapa. A placa de vídeo não sabe qual das duas está na frente, e elas piscavam. Tudo o que se vê da boca agora fica alguns centímetros para fora.

## 2026-12-28: o jogo cede antes de a memória da placa acabar

Uma batalha grande em uma placa de 2 GB, com outros programas abertos, fechava o jogo sem aviso. Agora ele acompanha a memória livre e simplifica sombras e bordas perto do limite, só durante aquela batalha. Devolver a qualidade no meio dela faria a imagem mudar várias vezes, então tudo volta no fim. A primeira versão mudava a suavização durante a luta, e uma filmagem mostrou o planeta e a nossa nave sumindo por quase um segundo. Ela passou a ser decidida no carregamento.

A leitura direta pelo Vulkan exigiria `unsafe`, que o projeto proíbe. A `nvml-wrapper` cobre as placas NVIDIA nos dois sistemas. As bibliotecas que cobrem todas as placas eram recentes e pouco usadas.

## 2026-12-28: uma falha da placa não perde a batalha

Continuar desenhando depois do erro faria a tela piscar, e recriar a parte gráfica sem fechar exigiria reenviar modelos e texturas que não ficam na memória principal. Fechar, reabrir e refazer a batalha pela fita usa o que o replay já tinha e volta ao mesmo passo. A fita vai para o disco aos poucos, porque em um ensaio o processo morreu antes de o jogo ser avisado da falha. Em uma batalha longa, a volta leva algum tempo, e a tela mostra o andamento.

## 2026-12-29: a tripulação é contada, e não simulada pessoa por pessoa

Um encouraçado de 216 m tinha 24 pessoas, e uma nave de guerra desse tamanho levaria centenas. Simular cada uma custaria demais e daria à morte de uma pessoa um peso que ela não teria em uma nave dessas. As pessoas passaram a ser contadas por setor e compartimento, e as baixas são sorteadas em grupo. Só os oficiais têm nome.

Com centenas a bordo, matar todos deixou de ser um jeito possível de vencer. Por isso uma nave sai de combate quando não tem mais a tripulação mínima, de 25% em uma nave pequena a 15% em uma grande.

A campanha mudou de formato. Converter as antigas exigiria inventar de onde vieram as pessoas novas, então elas são recusadas, como nas outras vezes em que o formato mudou.

## 2026-12-29: naves de até 500 m

As árvores paravam em 218 m. Os postos IX e X vão de 280 a 500 m, com casco, interior e armas próprios. Operações, sobrevivência e campanha continuam com as naves até o posto VIII, para as gigantes não mudarem a dificuldade desses modos.

A primeira versão explodia com um tiro. A chance de um paiol detonar dependia só do caminho percorrido dentro dele, e um paiol de 30 m parecia cheio de ponta a ponta. Nas gigantes a conta usa a densidade dos mísseis e a parte da carga em cada paiol. As naves menores continuam com a regra antiga.

Os detalhes dos cascos eram sorteados pela posição da classe na lista, e acrescentar naves mudaria todas as outras. Cada classe tem agora um número fixo.

## 2026-12-29: ficar sem propelente não encerra a batalha

Um tanque furado esvaziava a nave inteira em cerca de dois minutos, e nada na tela explicava por que ela tinha parado. Cada tanque passou a guardar a sua parte. Quem seca mesmo assim junta uma reserva pequena e lenta: o bastante para fugir ou se reposicionar, e pouco para lutar como antes. Recolher gelo ou destroços ficou de fora, porque uma nave parada não chega até eles.
