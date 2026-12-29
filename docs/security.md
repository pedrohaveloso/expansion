# Segurança

O jogo troca dados com outros computadores e substitui o próprio executável. Esta página lista o que ele recusa, onde a recusa acontece e qual teste falha se ela sumir.

Uma proteção nova entra aqui com o teste dela. O teste tenta a violação e também um caso legítimo, para que recusar tudo não passe por acerto. Antes de concluir, retire a proteção e veja o teste falhar.

## Atualização

O jogo baixa versões de um endereço público. Quem controlar esse endereço não pode controlar o jogo.

| Proteção | Onde | Teste |
| --- | --- | --- |
| Só vale uma versão assinada com a chave do projeto | `Release::open`, em `update.rs` | `nobody_else_can_publish` |
| O pacote precisa ter o hash assinado | `Source::update` | `a_swapped_package_is_refused` |
| Uma versão igual ou mais antiga é ignorada | `Source::look` | `the_same_or_an_older_release_changes_nothing` |
| Uma falha no meio deixa o jogo atual no lugar | `Source::update` | `a_missing_package_or_a_garbled_manifest_leaves_the_game_alone` |

## Sala

Quem tem o código pode se conectar, com o jogo original ou com um programa qualquer.

| Proteção | Onde | Teste |
| --- | --- | --- |
| O código não leva o endereço de casa quando há servidor de encontro | `code_for`, em `net/link.rs` | `the_code_hides_home_addresses_when_there_is_a_relay` |
| Sala cheia não aceita mais ninguém | `host` | `nobody_enters_a_full_room_or_with_a_bad_code` |
| Conexão muda perde o lugar em 8 s | `host` | `silent_connections_do_not_hold_the_door` |
| Quem não se apresenta com a versão certa também | `Room::dismiss_strangers`, em `view/online.rs` | `whoever_never_says_hello_is_shown_the_door` |
| Quem para de ler é desligado, e a fila dele não cresce sem fim | `Peer::send` | `whoever_stops_reading_is_let_go` |
| Mensagem de convidado tem até 64 KB | `read_steady` | `a_message_too_large_ends_the_conversation` |

## Batalha

O anfitrião decide a batalha, mas nenhum dos lados confia no outro.

| Proteção | Onde | Teste |
| --- | --- | --- |
| Comandos têm direção normalizada, potência limitada e alvo existente, inclusive as ordens às esquadrilhas e a cada caça, que precisam citar uma nave presente ou um ponto válido | `Console::controls`, em `sim/replica.rs` | `nonsense_from_the_wire_does_no_harm` |
| Munição que a classe não aceita, ou que não cabe no paiol, vira a mistura padrão | `Loadout::or_standard`, em `Plan::battle` | `nobody_loads_more_than_the_magazines_hold`, `interceptors_take_room_from_the_other_missiles` |
| Caças de outra nação, ou em quem não tem hangar, viram as esquadrilhas padrão | `Loadout::fits` | `guests_only_bring_craft_their_hangars_take`, `hangars_only_take_craft_of_their_nation` |
| Um caça precisa de um porta-naves que já está na batalha | `Newcomer::is_sound` | `craft_need_a_carrier_that_is_already_there` |
| Um convite precisa descrever uma batalha possível | `Visit::sit` | `only_battles_that_make_sense_are_joined` |
| Uma campanha recebida passa pela mesma conferência de uma salva | `Campaign::is_usable` | `campaigns_from_nowhere_are_refused`, `impossible_campaigns_are_refused` |
| Posição que não é um número não tem como ser escrita | `Steps`, em `sim/packing.rs` | `amounts_survive_the_trip`, `ships_reported_nowhere_stay_where_they_are` |
| Mísseis só citam naves presentes | `Torpedo::is_sound` | `torpedoes_of_missing_ships_are_ignored` |
| A tripulação de um boletim só vale se somar as pessoas que a classe leva | `Condition::write`, em `sim/replica.rs` | `a_crew_that_does_not_add_up_is_ignored` |
| Uma campanha só é aceita com a lotação exata de cada nave | `ShipRecord::is_crew_sound`, em `campaign.rs` | `a_save_with_more_people_than_the_ship_holds_is_refused` |
| Uma isca ativa só se passa por uma nave presente | `Battle::correct`, em `sim/replica.rs` | `drones_that_pass_for_missing_ships_are_ignored` |
| Um boletim só muda naves e mísseis que existem, e precisa de um ponto de referência válido | `Battle::correct`, em `sim/replica.rs` | `a_report_about_what_is_not_there_changes_nothing`, `a_report_from_nowhere_changes_nothing` |
| Ordem para um caça que não existe é ignorada | `Console::controls` | `orders_to_craft_that_do_not_exist_are_dropped` |
| Uma ordem à esquadra só cita naves que existem, só vale para o próprio lado, e o lugar de destino é um ponto válido a menos de mil quilômetros | `Battle::allows`, em `sim/mission.rs` | `orders_that_make_no_sense_are_refused` |
| Eventos só citam naves e peças presentes | `Event::fits` | `events_about_missing_parts_are_ignored` |
| Feitos só citam naves presentes, cada uma perdida uma vez | `Tally::fits` | `deeds_against_missing_ships_wait_until_they_arrive`, `nobody_is_lost_twice` |
| Uma batalha tem até 400 naves | `Battle::welcome` | `a_crowd_of_newcomers_stops_at_the_limit` |
| Uma batalha decidida em outro computador rende até 10.000 pontos | `reward`, em `career.rs` | `another_computer_cannot_hand_out_a_fortune` |

O anfitrião ainda pode trapacear dentro desses limites, por exemplo inventando acertos. Isso é aceito, porque quem joga escolhe em que sala entra.

## Disco

| Proteção | Onde | Teste |
| --- | --- | --- |
| Uma textura guardada só é usada se o arquivo estiver íntegro e tiver sido pintada pelo mesmo código | `open`, em `view/cache.rs` | `a_damaged_or_foreign_file_is_painted_again` |
| Um modelo guardado só é usado se o arquivo estiver íntegro e tiver sido feito pela mesma compilação do jogo | `read`, em `view/cache.rs` | `a_damaged_model_or_one_from_another_build_is_made_again` |
| Uma batalha interrompida só volta se o arquivo for da mesma compilação do jogo, e só até o último trecho inteiro | `Note::read`, em `view/rescue.rs` | `a_note_from_another_build_or_with_nothing_in_it_is_ignored`, `a_file_cut_short_leads_to_the_last_whole_part` |
| Uma batalha refeita que não termina no mesmo lugar é recusada | `Interrupted::relive`, em `view/rescue.rs` | `a_battle_that_comes_out_different_is_refused` |
| Apagar o cache só remove o que o jogo gravou | `files`, em `view/cache.rs` | `clearing_takes_what_the_game_made_and_nothing_else` |

## Repositório

- `gitleaks` roda no prek a cada commit e procura chaves e senhas.
- `cargo deny` roda antes de publicar e recusa dependências com falha conhecida ou licença fora da lista.
- `unsafe` é proibido no `Cargo.toml`.
- A chave que assina as versões fica fora do repositório, e `.gitignore` recusa arquivos `.key` e `.pem`.
