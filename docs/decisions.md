# Decisões

Registro em ordem cronológica. Uma decisão revista ganha uma entrada nova que aponta para a antiga.

## 2026-12-25: universo original

A ideia inicial era usar as facções, bandeiras e naves de uma série de TV. O jogo usa um universo próprio, porque esses desenhos têm dono, mesmo em um projeto que não será publicado. Da ficção científica realista ficam as mecânicas: inércia, virar para frear, defesa de ponto, munição contada e aceleração que machuca a tripulação.

## 2026-12-25: Bevy sobre Vulkan

O Bevy renderiza por wgpu, que usa Vulkan no Linux e no Windows. Isso evita escrever à mão iluminação PBR, sombras, bloom, interface e áudio. A máquina de referência tem uma GTX 1050 com 2 GB de memória de vídeo, então texturas e malhas são dimensionadas para ela.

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

O usuário pediu sons mais próximos de batalhas espaciais de séries. Medimos características gerais de alguns trechos (cerca de 75% da energia abaixo de 200 Hz, quase nada acima de 2 kHz) e apagamos a gravação. Os sons continuam sintetizados do zero, com um filtro que imita a vibração chegando pelo casco. Um teste em `audio.rs` protege esse perfil.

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
