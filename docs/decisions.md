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
