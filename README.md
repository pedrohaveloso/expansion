# Expansion

![Porta-naves da Coalizão em combate, com a Terra ao fundo](docs/images/battle.jpg)

Jogo de batalha entre naves espaciais para Windows e Linux, feito em Rust com Bevy e Vulkan. As naves têm inércia: para frear, é preciso virar e queimar o motor na direção oposta. Não existe barra de vida. Cada tiro atravessa a blindagem e atinge o que estiver no caminho, seja um reator, um tanque ou um tripulante.

Dá para jogar sozinho ou em até quatro pessoas pela internet. O universo, as naves e as bandeiras são originais, inspirados na ficção científica que leva a física a sério.

## Baixar

- [Windows](https://github.com/pedrohaveloso/expansion-releases/releases/latest/download/Expansion.exe)
- [Linux](https://github.com/pedrohaveloso/expansion-releases/releases/latest/download/Expansion-linux) (depois de baixar, `chmod +x Expansion-linux`)

É um arquivo só, sem instalador. Na primeira vez, o Windows avisa que o programa é desconhecido, porque ele não tem certificado pago: clique em "Mais informações" e em "Executar assim mesmo".

A partir daí o jogo se atualiza sozinho ao abrir, quando há internet. Ele só aceita versões com a assinatura do projeto. O que mudou em cada uma está no [histórico](CHANGELOG.md).

Precisa de uma placa de vídeo com Vulkan. A referência de desempenho é uma GTX 1050 de 2 GB.

## Modos

- **Carreira:** batalhas entre esquadras do mesmo posto. O que você faz rende pesquisa, e a pesquisa abre as próximas naves da árvore.
- **Instrução:** cinco lições curtas, de voar a comandar uma esquadra. Comece por aqui.
- **Campanha:** duas naves longe de casa, quatro setores hostis. Avarias, munição gasta e baixas seguem com você. Portos vendem reparos, reformas e naves, e um inimigo à deriva pode ser abordado. O progresso é salvo sozinho.
- **Operações:** doze missões com objetivos próprios, como escoltar um comboio, fugir de uma emboscada, tomar uma estação ou usar a única ogiva nuclear a bordo.
- **Sobrevivência:** ondas cada vez maiores, com recorde salvo.
- **Batalha livre:** qualquer nave das três árvores, até 64 de uma vez, em até três lados, com dez lugares, distância e obstáculos à escolha. Para uma luta equilibrada, escolha o total em "Esquadras" ou "Três nações", e o jogo divide as naves por igual. Em "Esquadras" e "Duelo", duas bandeiras escolhem contra qual nação lutar.

## Naves

São 165 naves, 55 por nação, cada uma com modelo próprio. Cada nação tem um tabuleiro dividido em eras, em que as naves descendem umas das outras. Elas se dividem em escolta, mísseis, linha, artilharia e assalto, e as últimas eras trazem os porta-naves. Cada nação tem ainda uma nave de guerra eletrônica, que cega os sensores inimigos, e uma de apoio, que conserta e reabastece a esquadra.

![Árvore de tecnologia do Diretório de Vênus](docs/images/tree.jpg)

A menor nave tem 28 m e a maior, 500 m, com 2.250 pessoas a bordo. Clicar em uma a abre em 3D, com a ficha ao lado. Cada nação tem seus próprios mísseis, railguns, canhões, lasers, obuseiros, foguetes, minas e canhões de bobinas, e nenhum é igual ao de outra. Vinte e quatro naves dos postos altos têm ainda uma arma que só elas levam.

Na **Oficina** você troca railgun, canhões, casco, radiadores e o que vai na baia de serviço. As peças vêm com a nave, mudam a aparência e os números dela, e o botão **Testar** abre um campo de tiro. Em **Paiol** ficam os mísseis e projéteis que ela leva e, nos porta-naves, o tipo de caça de cada esquadrilha.

## Jogar com amigos

Até quatro pessoas na mesma batalha, no Linux ou no Windows, sem instalar mais nada nem mexer no roteador.

1. Quem vai criar a partida abre **Com amigos**, clica em **Criar sala** e manda o código.
2. Os outros copiam o código e clicam em **Entrar com o código copiado**.
3. Quem criou escolhe o modo e inicia. A batalha abre para todos.

A batalha livre aceita as mesmas 64 naves com amigos, e a de cada pessoa entra na conta. Cada um escolhe a nave, e quem criou a sala decide os lados: dá para lutar uns contra os outros ou juntos. Em carreira, operações e sobrevivência todos ficam do mesmo lado. Na campanha, os convidados comandam naves da esquadra de quem criou a sala, e o progresso fica com essa pessoa.

Todos precisam da mesma versão do jogo, e a atualização automática cuida disso. Online não há pausa nem mudança na velocidade do tempo. Se alguém cair, o piloto automático assume a nave até a pessoa voltar. Se quem criou a sala sair, a partida acaba.

A conexão é direta entre os computadores sempre que os roteadores permitem. Quando não permitem, ela passa, criptografada, por servidores públicos da iroh, com mais atraso. A sala e a lista de jogadores do menu do `Esc` mostram qual das duas está em uso e o tempo de resposta.

## Controles

| Tecla | Ação |
| --- | --- |
| Mouse | olha em volta; a nave não gira junto |
| `W` (segurar) | vira a nave para onde a câmera olha e acelera |
| `W` duas vezes | mantém o motor ligado nesse rumo; olhe para onde quiser |
| `S` (segurar) | acelera no sentido contrário ao da câmera |
| `X` | para a nave |
| `C` (segurar) | câmera livre: a nave segue no mesmo rumo e a vista volta ao soltar |
| `E` | vai até o ponto ou a nave no centro da tela |
| `M` | mapa: clique e arraste para escolher destino e altura |
| `Shift` `Z` | mais potência, menos potência |
| `Shift` sem soltar | para um instante no limite de cruzeiro e passa dele; a tripulação não aguenta muito tempo |
| `A` `D` `Espaço` `Ctrl` | propulsores: esquerda, direita, subir, descer |
| `Y` | igualar a velocidade com a do alvo |
| `F` | manter o nariz na solução de tiro |
| `1` `2` `3` e clique | railgun, canhões de defesa no manual, mísseis; `1` ou `3` de novo troca a munição |
| `4` e clique | arma especial: laser, obuseiro, foguetes, minas, interferidor ou canhão de bobinas |
| `5` | pegar os caças; de novo, troca quem ouve: todos, Alfa ou Bravo. Um clique manda atacar ou proteger quem está na mira |
| `5` (segurar) | ordens aos caças: mova o mouse para atacar, proteger, patrulhar ou voltar, e solte |
| `6` e clique | o mesmo, com um caça de cada vez |
| `U` | recolher a esquadrilha, ou só o caça escolhido com `6` |
| `O` | ver a batalha pelo caça; de novo, volta para a nave |
| `G` (segurar) | lançar mísseis sem trocar de arma |
| `8` | voo do míssil: direto, leque ou silencioso |
| `H` | escolher o sistema do alvo a atingir |
| `R` | canhões automáticos: fogo livre, só defesa, cessar fogo |
| `V` | soltar iscas |
| Botão direito | mira telescópica; a roda ajusta o zoom |
| `T` | escolhe o alvo na mira; de novo, passa para o próximo |
| `Tab` (segurar) | placar: quem está em cada lado, quem ainda luta e o que cada nave fez |
| `N` | quadro de avarias: clique no que deve ser consertado primeiro |
| `L` `K` | radiadores, pressurizar a cabine |
| `B` | ejetar o reator em falha |
| `I` | energia do reator: igual, motor, armas, defesa |
| `7` (segurar) | usar a baia de serviço, com tanque de calor ou iscas ativas |
| `J` | recuar: a 22 km de todos os inimigos, a nave escapa |
| `F5` a `F8` | esquadra: livre, atacar meu alvo, me cobrir, recuar |
| `F4` | dar as ordens a toda a esquadra ou a uma nave; no mapa, clique nas naves e `Shift` para escolher várias |
| `F3` `F2` | distância de combate e formação da esquadra |
| `Q` ou `Enter` | pausa tática; dá para olhar e dar ordens |
| `,` `.` | tempo mais lento, mais rápido |
| `P` | piloto automático |
| `Alt` (segurar) | nome e tecla de tudo que está na tela |
| `F1` | lista de teclas |
| `Esc` | fecha o mapa, o quadro, a lista ou a câmera do caça; sem nada aberto, abre o menu, que online também lista os jogadores |

No fim de uma batalha, **Rever** no relatório mostra tudo de novo, do começo, de qualquer nave ou com a câmera livre.

Tudo isso pode ser trocado em **Configurações**, **Teclas**. Com um controle: alavanca esquerda move, direita olha, gatilho direito atira e o esquerdo aproxima, `RB` lança mísseis, `LB` solta iscas, o direcional escolhe a arma, `A` para, `B` aponta o nariz, `X` muda os canhões e `Y` troca de alvo. Os menus usam o mouse.

Se a sua nave for destruída, a batalha continua e você assiste:

| Tecla | Ação |
| --- | --- |
| `T` | acompanhar outra nave aliada, com o som de dentro dela |
| `C` | câmera livre; de novo, volta para a nave |
| `W` `A` `S` `D` `Espaço` `Ctrl` | voar com a câmera livre; `Shift` acelera e a roda muda a velocidade |
| `Enter` | encerrar a batalha |

No mapa, com naves da esquadra escolhidas, um clique manda atacar uma inimiga ou ir até um ponto. Sem ninguém escolhido, clicar em um inimigo o seleciona ou, com os caças na mão (`5`), manda-os até ele. Com eles na mão, um lugar vazio vira ponto de patrulha. O botão direito gira a vista, `C` a alinha de cima ou de lado e a roda aproxima. Fora das partidas com amigos, o tempo para ao abrir, e `Q` o solta.

A nave tem inércia, mas os propulsores gastam sozinhos a deriva lateral: ao soltar o `W`, ela segue para a frente e para de escorregar em alguns segundos. Em Configurações, "Pilotagem" muda isso para assistida, em que o motor também corrige o rumo, ou para inércia pura.

Com um alvo selecionado, a régua embaixo da planta dele, à direita, mostra se o míssil chega: na parte cheia acerta mesmo que o alvo fuja, na tracejada só se ele não fugir.

Volume, velocidade do mouse, qualidade gráfica e tamanho da interface ficam em Configurações, também disponível na pausa. Com "Resolução automática", o jogo desenha a cena com menos pontos enquanto a placa de vídeo não dá conta.

Configurações, recordes, carreira e campanha ficam em `~/.local/share/expansion`, ou em `%APPDATA%\expansion` no Windows. As naves e texturas já prontas ficam à parte, em `~/.cache/expansion` ou `%LOCALAPPDATA%\expansion\cache`, e ocupam até 1 GB; Configurações mostra quanto e permite apagar. Se o jogo não conseguir ler um dos arquivos salvos, ele começa do zero e guarda o antigo na mesma pasta, com um nome como `career.old-1.json`.

## Compilar

Precisa do [rustup](https://rustup.rs), que instala sozinho a versão do Rust indicada em `rust-toolchain.toml`. No Debian, também dos pacotes `libasound2-dev` e `libudev-dev`.

```bash
cargo run --release     # joga sem instalar
./scripts/install.sh    # copia para ~/.local/bin e cria o atalho no menu de aplicativos
```

Para gerar a versão de Windows a partir do Linux:

```bash
cargo install --locked cargo-xwin
./scripts/windows.sh    # cria dist/Expansion.exe
```

O script precisa de `clang`, `lld` e `llvm`. Na primeira vez ele baixa o SDK da Microsoft e, com isso, aceita a licença dele. Uma versão compilada assim não se atualiza sozinha.

## Mexer no código

```bash
cargo install --locked cargo-deny prek
prek install                # confere formatação, Clippy, testes e segredos a cada commit
cargo test                  # leva cerca de meio minuto depois da primeira compilação
```

Os testes não abrem janela. Para ver uma tela sem jogar até ela, há opções como `--page` e `--demo`, descritas em [Arquitetura](docs/architecture.md#ver-sem-jogar). A simulação fica em `src/sim/` e não depende da renderização, então dá para mudar uma regra e testá-la sem abrir o jogo.

Quem publica a própria versão precisa de outra chave de assinatura e de outro endereço de atualização. O passo a passo está em [Publicação e atualização](docs/architecture.md#publicação-e-atualização).

## Documentação

- [Projeto de jogo](docs/design.md): o que o jogo quer ser e por quê.
- [Produto](PRODUCT.md) e [sistema visual](DESIGN.md): para quem é, como a interface se parece e por quê.
- [Mecânicas](docs/mechanics.md): dano, armas, calor, tripulação e números de balanceamento.
- [Arquitetura](docs/architecture.md): como o código se divide e onde mexer.
- [Segurança](docs/security.md): o que protege quem joga em rede e quem atualiza, e o teste de cada proteção.
- [Decisões](docs/decisions.md): o que foi escolhido e por quê.
- [Histórico](CHANGELOG.md): o que mudou em cada versão.

## Licença

O Expansion é software livre, sob a [GNU GPL](LICENSE) versão 3 ou, se você preferir, qualquer versão posterior. Dá para usar, estudar, modificar e distribuir. Quem distribui o jogo, modificado ou não, precisa oferecer o código-fonte sob a mesma licença.

A interface usa a fonte [IBM Plex Sans Condensed](https://github.com/IBM/plex), sob a [licença OFL](assets/fonts/LICENSE.txt). Os mapas dos planetas são do [Solar System Scope](https://www.solarsystemscope.com/textures/), sob [CC BY 4.0](assets/planets/LICENSE.txt), com mudanças. Os efeitos sonoros partem de [gravações CC0 e de domínio público](assets/sounds/LICENSE.txt).
